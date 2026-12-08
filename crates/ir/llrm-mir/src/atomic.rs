//! Atomic instructions as the pipeline sees them: calls nothing may move.
//!
//! `Opcode::Atomic` is read, written, verified and run as itself. Between
//! `hidden` and `lowered` the optimizer sees only a call of an undefined
//! function, which every pass already treats as reading and writing any
//! memory, never removed, merged or reordered, so no pass needs to know
//! what an atomic is. `lowered` then makes each of them what the target does.
//!
//! The name of the function states the instruction: `llrm.atomic.{kind}.
//! {ordering}.{failure}.{scope}.{volatile}.a{align}.t{n}`, `n` told apart by
//! the signature.
//!
//! # Used by
//! the driver's `optimized`, around the pipeline.

use crate::module::{GlobalKind, InstId, Linkage, Module, Operand};
use crate::opcode::{AtomicInfo, AtomicKind, AtomicOrdering, CallInfo, Flags, Opcode, RMW_OPS, RmwOp, Tail};
use crate::types::{Type, TypeId};

const PREFIX: &str = "llrm.atomic.";

fn kind_name(kind: AtomicKind) -> String {
    match kind {
        AtomicKind::Load => "load".to_owned(),
        AtomicKind::Store => "store".to_owned(),
        AtomicKind::Fence => "fence".to_owned(),
        AtomicKind::CmpXchg { weak, .. } => if weak { "cmpxchgweak" } else { "cmpxchg" }.to_owned(),
        AtomicKind::Rmw(op) => {
            format!("rmw{}", RMW_OPS.iter().find(|(one, _)| *one == op).map_or("xchg", |(_, name)| name))
        }
    }
}

/// The name of the function that stands for `info`, `n` apart from the
/// others of another signature.
fn name_of(
    info: AtomicInfo,
    n: usize,
) -> String {
    let failure = match info.kind {
        AtomicKind::CmpXchg { failure, .. } => failure.spelling(),
        _ => "-",
    };
    format!(
        "{PREFIX}{}.{}.{failure}.{}.{}.a{}.t{n}",
        kind_name(info.kind),
        info.ordering.spelling(),
        if info.single_thread { "st" } else { "sys" },
        if info.volatile { "v" } else { "nv" },
        info.align.unwrap_or(0)
    )
}

/// The instruction a function name stands for.
pub fn decode(name: &str) -> Option<AtomicInfo> {
    let rest = name.strip_prefix(PREFIX)?;
    let parts: Vec<&str> = rest.split('.').collect();
    let [kind, ordering, failure, scope, volatile, align, _] = parts[..] else { return None };
    let ordering = AtomicOrdering::named(ordering)?;
    let kind = match kind {
        "load" => AtomicKind::Load,
        "store" => AtomicKind::Store,
        "fence" => AtomicKind::Fence,
        "cmpxchg" | "cmpxchgweak" => {
            AtomicKind::CmpXchg { failure: AtomicOrdering::named(failure)?, weak: kind == "cmpxchgweak" }
        }
        other => {
            let op = other.strip_prefix("rmw")?;
            AtomicKind::Rmw(RMW_OPS.iter().find(|(_, name)| *name == op)?.0)
        }
    };
    let align = align.strip_prefix('a')?.parse::<u64>().ok()?;
    Some(AtomicInfo {
        kind,
        ordering,
        single_thread: scope == "st",
        volatile: volatile == "v",
        align: (align != 0).then_some(align),
    })
}

/// Every atomic instruction of `module` a call of its function.
pub fn hidden(module: &mut Module) -> Result<(), String> {
    let mut found: Vec<(usize, InstId, AtomicInfo)> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            if let Opcode::Atomic(info) = function.instruction(inst).opcode {
                found.push((at, inst, info));
            }
        }
    }
    let mut signatures: Vec<TypeId> = Vec::new();
    for (at, inst, info) in found {
        let GlobalKind::Function(function) = &module.globals[at].kind else { continue };
        let instruction = function.instruction(inst).clone();
        let parameters: Vec<TypeId> = instruction
            .operands
            .iter()
            .map(|&one| function.operand_type(&module.context, one).ok_or("an atomic operand has a type"))
            .collect::<Result<_, _>>()?;
        let signature =
            module.context.types.intern(Type::Function { returns: instruction.ty, parameters, variadic: false });
        let n = signatures
            .iter()
            .position(|&one| one == signature)
            .unwrap_or_else(
                || {
                    signatures.push(signature);
                    signatures.len() - 1
                },
            );
        let name = name_of(info, n);
        let callee = match module.named(&name) {
            Some(id) => id,
            None => module.add_function(&name, signature, Linkage::External)?,
        };
        let reference = module.reference(callee);
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let call = CallInfo {
            function_type: signature,
            calling_convention: 0,
            return_attrs: Vec::new(),
            argument_attrs: vec![Vec::new(); instruction.operands.len()],
            attrs: Vec::new(),
            tail: Tail::default(),
        };
        let mut operands = instruction.operands.clone();
        operands.push(Operand::Constant(reference));
        let made =
            function.create_instruction(Opcode::Call(Box::new(call)), instruction.ty, operands, Flags::default(), None);
        function.insert(made, crate::edit::Position::Before(inst)).map_err(|why| why.to_string())?;
        if let (Some(old), Some(new)) = (instruction.result, function.instruction(made).result) {
            function.replace_all_uses_with(old, Operand::Value(new));
        }
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    Ok(())
}

/// The call target that stands for `info` on `signature`, made if the module
/// has none: the name's `t{n}` is the first that no other signature holds.
pub fn hidden_callee(
    module: &mut Module,
    info: AtomicInfo,
    signature: TypeId,
) -> Result<Operand, String> {
    let mut n = 0;
    let callee = loop {
        let name = name_of(info, n);
        match module.named(&name) {
            None => break module.add_function(&name, signature, Linkage::External)?,
            Some(id)
                if matches!(
                    &module.globals[id.0 as usize].kind,
                    GlobalKind::Function(f) if f.ty == signature
                ) =>
            {
                break id;
            }
            Some(_) => n += 1,
        }
    };
    Ok(Operand::Constant(module.reference(callee)))
}

/// The inverse of [`hidden`]: every call of a `llrm.atomic.*` function is the
/// atomic instruction again. For printing a module the pin's `llc` reads.
pub fn restored(module: &mut Module) -> Result<(), String> {
    let mut found: Vec<(usize, InstId, AtomicInfo)> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            let Some(callee) = crate::memory::callee(&module.context, function, inst) else { continue };
            if let Some(info) = module.globals[callee.0 as usize].name.as_deref().and_then(decode) {
                found.push((at, inst, info));
            }
        }
    }
    for (at, inst, info) in found {
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let call = function.instruction(inst).clone();
        let operands = call.operands[..call.operands.len() - 1].to_vec();
        let made = function.create_instruction(Opcode::Atomic(info), call.ty, operands, Flags::default(), None);
        function.insert(made, crate::edit::Position::Before(inst)).map_err(|why| why.to_string())?;
        if let (Some(old), Some(new)) = (call.result, function.instruction(made).result) {
            function.replace_all_uses_with(old, Operand::Value(new));
        }
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    Ok(())
}

/// Whether x86 does `op` in a `lock`ed instruction (`xchg`, `lock xadd`, and
/// `lock and`/`or`/`xor` where the result is unread): the others are `CmpXChg`
/// in `X86TargetLowering::shouldExpandAtomicRMWInIR`.
pub fn x86_locked(
    op: RmwOp,
    unread: bool,
) -> bool {
    match op {
        RmwOp::Xchg | RmwOp::Add | RmwOp::Sub => true,
        RmwOp::And | RmwOp::Or | RmwOp::Xor => unread,
        _ => false,
    }
}

/// Every call `hidden` made an instruction of the target. A load, or a store
/// short of `seq_cst`, of at most `native` bits is a volatile plain access
/// where `tso` (x86: every access is acquire and release already) or the
/// ordering is `monotonic` or `unordered`; a fence short of `seq_cst` is
/// nothing there. Where the target `locked` selects `xchg` itself, an exchange
/// and a `seq_cst` store stay calls it takes; where it has `rmw` (`lock xadd`,
/// `lock cmpxchg`, `lock add`: a 486 and later), so do an `add` or `sub`, a
/// compare-exchange, and an `and`, `or` or `xor` whose result nothing reads
/// ([`x86_locked`]: the rest were made compare-exchange loops before this,
/// `llrm_transforms::atomicexpand`; one still here is refused by name). Where
/// the target selects `atomic_load_N` and `atomic_store_N` itself (`accesses`:
/// M68kInstrAtomics.td), a load or store of at most `native` bits stays a call
/// it takes, its ordering carried to the memory operand. What the target has no
/// instruction for is refused, never made a plain access.
pub fn lowered(
    module: &mut Module,
    native: u32,
    tso: bool,
    locked: bool,
    rmw: bool,
    cas: bool,
    accesses: bool,
) -> Result<(), String> {
    let mut found: Vec<(usize, InstId, AtomicInfo)> = Vec::new();
    let mut kept = vec![false; module.globals.len()];
    let mut called: Vec<usize> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            let Some(callee) = crate::memory::callee(&module.context, function, inst) else { continue };
            if let Some(info) = module.globals[callee.0 as usize].name.as_deref().and_then(decode) {
                found.push((at, inst, info));
                called.push(callee.0 as usize);
            }
        }
    }
    for ((at, inst, info), callee) in found.into_iter().zip(called) {
        if accesses
            && matches!(info.kind, AtomicKind::Load | AtomicKind::Store)
            && accessed_bits(module, at, inst, info).is_some_and(|bits| bits <= native)
        {
            kept[callee] = true;
            continue;
        }
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let instruction = function.instruction(inst).clone();
        let accessed = match info.kind {
            AtomicKind::Load => Some(instruction.ty),
            AtomicKind::Store => function.operand_type(&module.context, instruction.operands[0]),
            AtomicKind::Fence => None,
            _ => function.operand_type(&module.context, instruction.operands[1]),
        };
        let bits = accessed.and_then(|ty| module.context.types.int_bits(ty));
        let spelled = format!("{} {}", kind_name(info.kind), info.ordering.spelling());
        // A fence stays for the instruction selector, which makes one that
        // needs no instruction a compiler barrier (`MEMBARRIER`).
        if info.kind == AtomicKind::Fence {
            kept[callee] = true;
            continue;
        }
        if let Some(bits) = bits.filter(|&bits| bits > native) {
            libcall(module, at, inst, info, bits)?;
            continue;
        }
        let exchange = matches!(info.kind, AtomicKind::Rmw(RmwOp::Xchg))
            || (info.kind == AtomicKind::Store && info.ordering == AtomicOrdering::SeqCst);
        if locked && exchange {
            kept[callee] = true;
            continue;
        }
        // `cas`: a target with a compare-and-swap instruction and no other
        // read-modify-write (a 68020's `cas`)
        if cas && matches!(info.kind, AtomicKind::CmpXchg { .. }) {
            kept[callee] = true;
            continue;
        }
        if rmw {
            let unread = instruction.result.is_none_or(|result| function.users(result).is_empty());
            let lockable = match info.kind {
                AtomicKind::CmpXchg { .. } => true,
                AtomicKind::Rmw(op) => x86_locked(op, unread),
                _ => false,
            };
            if lockable {
                kept[callee] = true;
                continue;
            }
            if matches!(info.kind, AtomicKind::Rmw(_)) {
                return Err(format!("`{spelled}` needs a compare-exchange loop, which was not made for it"));
            }
        }
        let ordered = info.ordering > AtomicOrdering::Monotonic;
        if ordered && !tso && matches!(info.kind, AtomicKind::Load | AtomicKind::Store) {
            return Err(format!("`{spelled}` is not lowered for this target: it has no acquire or release access yet"));
        }
        let plain = match (info.kind, info.ordering) {
            (AtomicKind::Load, _) => Opcode::Load { align: info.align, volatile: true },
            (AtomicKind::Store, order) if order != AtomicOrdering::SeqCst => {
                Opcode::Store { align: info.align, volatile: true }
            }
            _ => return Err(format!("`{spelled}` is not lowered for this target yet")),
        };
        let operands = instruction.operands[..instruction.operands.len() - 1].to_vec();
        let made = function.create_instruction(plain, instruction.ty, operands, Flags::default(), None);
        function.insert(made, crate::edit::Position::Before(inst)).map_err(|why| why.to_string())?;
        if let (Some(old), Some(new)) = (instruction.result, function.instruction(made).result) {
            function.replace_all_uses_with(old, Operand::Value(new));
        }
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    // Their declarations have no caller left, and the assembler has no symbol
    // for one.
    let gone: Vec<bool> = module
        .globals
        .iter()
        .enumerate()
        .map(|(n, global)| {
            !kept.get(n).copied().unwrap_or(false) && global.name.as_deref().is_some_and(|name| decode(name).is_some())
        })
        .collect();
    module.retain_globals(&|id| !gone[id.0 as usize]);
    Ok(())
}

/// The `__atomic_*` function that stands for `info` at `bytes`, and its
/// parameter list: `T load(ptr, order)`, `void store(ptr, T, order)`,
/// `T exchange|fetch_OP(ptr, T, order)`, `bool compare_exchange(ptr, ptr
/// expected, T, success, failure)`.
fn libcall_name(
    info: AtomicInfo,
    bytes: u32,
) -> Option<String> {
    let op = match info.kind {
        AtomicKind::Load => "load".to_owned(),
        AtomicKind::Store => "store".to_owned(),
        AtomicKind::CmpXchg { .. } => "compare_exchange".to_owned(),
        AtomicKind::Rmw(RmwOp::Xchg) => "exchange".to_owned(),
        AtomicKind::Rmw(op @ (RmwOp::Add | RmwOp::Sub | RmwOp::And | RmwOp::Nand | RmwOp::Or | RmwOp::Xor)) => {
            format!("fetch_{}", RMW_OPS.iter().find(|(one, _)| *one == op)?.1)
        }
        _ => return None,
    };
    Some(format!("__atomic_{op}_{bytes}"))
}

/// The C ABI's `memory_order` (`toCABI`): `relaxed` is 0 for `unordered` and
/// `monotonic`.
fn memory_order(ordering: AtomicOrdering) -> i128 {
    match ordering {
        AtomicOrdering::Unordered | AtomicOrdering::Monotonic => 0,
        AtomicOrdering::Acquire => 2,
        AtomicOrdering::Release => 3,
        AtomicOrdering::AcqRel => 4,
        AtomicOrdering::SeqCst => 5,
    }
}

/// `AtomicExpandPass::expandAtomicOpToLibcall`: an access wider than the
/// target's widest atomic one (`bits`) is a call of the runtime's
/// `__atomic_*_N` (libatomic, compiler-rt), as the pin's `llc` makes it on a
/// 486 for `i64`. A compare-exchange passes its expected value through a stack
/// slot and gets it back with the result; a read-modify-write the runtime has
/// no `fetch_` for (`max`, `min`, `umax`, `umin`) is refused: the pass's
/// compare-exchange loop is not translated.
fn libcall(
    module: &mut Module,
    at: usize,
    inst: InstId,
    info: AtomicInfo,
    bits: u32,
) -> Result<(), String> {
    let spelled = format!("{} {}", kind_name(info.kind), info.ordering.spelling());
    let name =
        (matches!(bits, 8 | 16 | 32 | 64 | 128)).then(|| libcall_name(info, bits / 8)).flatten().ok_or_else(|| {
            format!("`{spelled}` of {bits} bits is not supported: no `__atomic_*` function stands for it")
        })?;
    let types = &module.context.types;
    let (pointer, void, i8_type, i32_type) = (types.ptr(0), types.void(), types.int(8), types.int(32));
    let GlobalKind::Function(function) = &module.globals[at].kind else { return Ok(()) };
    let call = function.instruction(inst).clone();
    let operands = call.operands[..call.operands.len() - 1].to_vec();
    // (what the call returns, its parameters)
    let (value_type, parameters, returns) = match info.kind {
        AtomicKind::Load => (call.ty, vec![pointer, i32_type], call.ty),
        AtomicKind::Store => {
            let value = function.operand_type(&module.context, operands[0]).ok_or("a stored value has a type")?;
            (value, vec![pointer, value, i32_type], void)
        }
        AtomicKind::Rmw(_) => {
            let value = function.operand_type(&module.context, operands[1]).ok_or("an operand has a type")?;
            (value, vec![pointer, value, i32_type], value)
        }
        AtomicKind::CmpXchg { .. } => {
            let value = function.operand_type(&module.context, operands[1]).ok_or("an operand has a type")?;
            (value, vec![pointer, pointer, value, i32_type, i32_type], i8_type)
        }
        AtomicKind::Fence => return Err(format!("`{spelled}` has no `__atomic_*` function")),
    };
    let signature = module.context.types.intern(Type::Function { returns, parameters, variadic: false });
    let callee = match module.named(&name) {
        Some(id) => id,
        None => module.add_function(&name, signature, Linkage::External)?,
    };
    let reference = module.reference(callee);
    let order = |module: &Module, ordering| Operand::Constant(module.context.int(i32_type, memory_order(ordering)));
    let (first_order, second_order) = match info.kind {
        AtomicKind::CmpXchg { failure, .. } => (order(module, info.ordering), Some(order(module, failure))),
        _ => (order(module, info.ordering), None),
    };
    let GlobalKind::Function(function) = &mut module.globals[at].kind else { return Ok(()) };
    let place = crate::edit::Position::Before(inst);
    let slot = if matches!(info.kind, AtomicKind::CmpXchg { .. }) {
        // the expected value's slot, among the entry block's allocas
        let entry = function.entry().ok_or("an atomic in a function with a body")?;
        let first =
            function.iter_block(entry).find(|&one| !matches!(function.instruction(one).opcode, Opcode::Alloca { .. }));
        let alloca = function.create_instruction(
            Opcode::Alloca { allocated: value_type, align: None, address_space: 0 },
            pointer,
            Vec::new(),
            Flags::default(),
            Some("atomic.expected"),
        );
        function.insert(alloca, first.map_or(crate::edit::Position::End(entry), crate::edit::Position::Before))?;
        let slot = Operand::Value(function.instruction(alloca).result.ok_or("an alloca is a pointer")?);
        let store = function.create_instruction(
            Opcode::Store { align: None, volatile: false },
            void,
            vec![operands[1], slot],
            Flags::default(),
            None,
        );
        function.insert(store, place).map_err(|why| why.to_string())?;
        Some(slot)
    } else {
        None
    };
    let mut arguments: Vec<Operand> = match info.kind {
        AtomicKind::Load => vec![operands[0]],
        AtomicKind::Store => vec![operands[1], operands[0]],
        AtomicKind::Rmw(_) => vec![operands[0], operands[1]],
        AtomicKind::CmpXchg { .. } => vec![operands[0], slot.ok_or("a slot")?, operands[2]],
        AtomicKind::Fence => Vec::new(),
    };
    arguments.push(first_order);
    arguments.extend(second_order);
    let info_call = CallInfo {
        function_type: signature,
        calling_convention: 0,
        return_attrs: Vec::new(),
        argument_attrs: vec![Vec::new(); arguments.len()],
        attrs: Vec::new(),
        tail: Tail::default(),
    };
    arguments.push(Operand::Constant(reference));
    let made =
        function.create_instruction(Opcode::Call(Box::new(info_call)), returns, arguments, Flags::default(), None);
    function.insert(made, place).map_err(|why| why.to_string())?;
    let result = function.instruction(made).result;
    if let AtomicKind::CmpXchg { .. } = info.kind {
        // `{ T, i1 }`: the slot's value and whether the call said it swapped
        let flag_type = module.context.types.int(1);
        let zero = Operand::Constant(module.context.int(i8_type, 0));
        let poison = Operand::Constant(
            module
                .context
                .constant(crate::context::Constant { ty: call.ty, kind: crate::context::ConstantKind::Poison }),
        );
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { return Ok(()) };
        let loaded = function.create_instruction(
            Opcode::Load { align: None, volatile: false },
            value_type,
            vec![slot.ok_or("a slot")?],
            Flags::default(),
            None,
        );
        function.insert(loaded, place).map_err(|why| why.to_string())?;
        let swapped = function.create_instruction(
            Opcode::ICmp(crate::opcode::IntPredicate::Ne),
            flag_type,
            vec![Operand::Value(result.ok_or("a call result")?), zero],
            Flags::default(),
            None,
        );
        function.insert(swapped, place).map_err(|why| why.to_string())?;
        let with_value = function.create_instruction(
            Opcode::InsertValue(vec![0]),
            call.ty,
            vec![poison, Operand::Value(function.instruction(loaded).result.ok_or("a load result")?)],
            Flags::default(),
            None,
        );
        function.insert(with_value, place).map_err(|why| why.to_string())?;
        let both = function.create_instruction(
            Opcode::InsertValue(vec![1]),
            call.ty,
            vec![
                Operand::Value(function.instruction(with_value).result.ok_or("an insertvalue result")?),
                Operand::Value(function.instruction(swapped).result.ok_or("a compare result")?),
            ],
            Flags::default(),
            None,
        );
        function.insert(both, place).map_err(|why| why.to_string())?;
        if let (Some(old), Some(new)) = (call.result, function.instruction(both).result) {
            function.replace_all_uses_with(old, Operand::Value(new));
        }
    } else if let (Some(old), Some(new)) = (call.result, result) {
        function.replace_all_uses_with(old, Operand::Value(new));
    }
    let GlobalKind::Function(function) = &mut module.globals[at].kind else { return Ok(()) };
    function.erase(inst).map_err(|why| why.to_string())?;
    Ok(())
}

/// The `__sync_*` function the pin's M68k selects for a read-modify-write or a
/// compare-exchange of `bytes` below a 68020 (`ATOMIC_LOAD_*`, `ATOMIC_SWAP`
/// and `ATOMIC_CMP_SWAP` are `LibCall`): `T __sync_fetch_and_OP_N(ptr, T)`, `T
/// __sync_lock_test_and_set_N(ptr, T)`, `T __sync_val_compare_and_swap_N(ptr,
/// expected, new)`; each returns the old value.
fn sync_name(
    info: AtomicInfo,
    bytes: u32,
) -> Option<String> {
    let op = match info.kind {
        AtomicKind::CmpXchg { .. } => "val_compare_and_swap".to_owned(),
        AtomicKind::Rmw(RmwOp::Xchg) => "lock_test_and_set".to_owned(),
        AtomicKind::Rmw(op @ (RmwOp::Add | RmwOp::Sub | RmwOp::And | RmwOp::Nand | RmwOp::Or | RmwOp::Xor)) => {
            format!("fetch_and_{}", RMW_OPS.iter().find(|(one, _)| *one == op)?.1)
        }
        _ => return None,
    };
    Some(format!("__sync_{op}_{bytes}"))
}

/// Every read-modify-write and compare-exchange of at most `native` bits
/// `hidden` made calls of, as the `__sync_*` call a target with no such
/// instruction makes of it (`cas`: the compare-exchange it has an instruction
/// for is left); run before [`lowered`]. A compare-exchange's
/// `{ T, i1 }` is the old value and whether it was the expected one. The
/// operations the runtime has no `__sync_` function for (`max`, `min`, `umax`,
/// `umin`) are refused.
pub fn sync_libcalled(
    module: &mut Module,
    native: u32,
    cas: bool,
) -> Result<(), String> {
    let mut found: Vec<(usize, InstId, AtomicInfo)> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            let Some(callee) = crate::memory::callee(&module.context, function, inst) else { continue };
            if let Some(info) = module.globals[callee.0 as usize].name.as_deref().and_then(decode)
                && (matches!(info.kind, AtomicKind::Rmw(_))
                    || (!cas && matches!(info.kind, AtomicKind::CmpXchg { .. })))
            {
                found.push((at, inst, info));
            }
        }
    }
    for (at, inst, info) in found {
        let GlobalKind::Function(function) = &module.globals[at].kind else { continue };
        let call = function.instruction(inst).clone();
        let operands = call.operands[..call.operands.len() - 1].to_vec();
        let value = function.operand_type(&module.context, operands[1]).ok_or("an operand has a type")?;
        let Some(bits) = module.context.types.int_bits(value).filter(|&bits| bits <= native) else { continue };
        let name = sync_name(info, bits / 8).ok_or_else(|| {
            format!(
                "`{}` is not lowered for this target: AtomicExpandPass's compare-exchange loop is not translated",
                kind_name(info.kind)
            )
        })?;
        let pointer = module.context.types.ptr(0);
        let parameters = if matches!(info.kind, AtomicKind::CmpXchg { .. }) {
            vec![pointer, value, value]
        } else {
            vec![pointer, value]
        };
        let signature = module.context.types.intern(Type::Function { returns: value, parameters, variadic: false });
        let callee = match module.named(&name) {
            Some(id) => id,
            None => module.add_function(&name, signature, Linkage::External)?,
        };
        let reference = module.reference(callee);
        let flag = module.context.types.int(1);
        let poison = Operand::Constant(
            module
                .context
                .constant(crate::context::Constant { ty: call.ty, kind: crate::context::ConstantKind::Poison }),
        );
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let place = crate::edit::Position::Before(inst);
        let mut arguments = operands.clone();
        let call_info = CallInfo {
            function_type: signature,
            calling_convention: 0,
            return_attrs: Vec::new(),
            argument_attrs: vec![Vec::new(); arguments.len()],
            attrs: Vec::new(),
            tail: Tail::default(),
        };
        arguments.push(Operand::Constant(reference));
        let made =
            function.create_instruction(Opcode::Call(Box::new(call_info)), value, arguments, Flags::default(), None);
        function.insert(made, place).map_err(|why| why.to_string())?;
        let old = Operand::Value(function.instruction(made).result.ok_or("a call result")?);
        if let AtomicKind::CmpXchg { .. } = info.kind {
            let swapped = function.create_instruction(
                Opcode::ICmp(crate::opcode::IntPredicate::Eq),
                flag,
                vec![old, operands[1]],
                Flags::default(),
                None,
            );
            function.insert(swapped, place).map_err(|why| why.to_string())?;
            let with_value = function.create_instruction(
                Opcode::InsertValue(vec![0]),
                call.ty,
                vec![poison, old],
                Flags::default(),
                None,
            );
            function.insert(with_value, place).map_err(|why| why.to_string())?;
            let both = function.create_instruction(
                Opcode::InsertValue(vec![1]),
                call.ty,
                vec![
                    Operand::Value(function.instruction(with_value).result.ok_or("an insertvalue result")?),
                    Operand::Value(function.instruction(swapped).result.ok_or("a compare result")?),
                ],
                Flags::default(),
                None,
            );
            function.insert(both, place).map_err(|why| why.to_string())?;
            if let (Some(was), Some(new)) = (call.result, function.instruction(both).result) {
                function.replace_all_uses_with(was, Operand::Value(new));
            }
        } else if let Some(was) = call.result {
            function.replace_all_uses_with(was, old);
        }
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    Ok(())
}

/// The width of the value the load or store `inst` (a call `hidden` made)
/// moves; a pointer or a float is as wide as the layout says.
fn accessed_bits(
    module: &Module,
    at: usize,
    inst: InstId,
    info: AtomicInfo,
) -> Option<u32> {
    let GlobalKind::Function(function) = &module.globals[at].kind else { return None };
    let instruction = function.instruction(inst);
    let accessed = match info.kind {
        AtomicKind::Load => Some(instruction.ty),
        _ => function.operand_type(&module.context, instruction.operands[0]),
    }?;
    module
        .context
        .types
        .int_bits(accessed)
        .or_else(
            || {
                let layout = crate::datalayout::DataLayout::parse(module.datalayout.as_deref()?).ok()?;
                u32::try_from(layout.size_bits(&module.context.types, accessed)).ok()
            },
        )
}

/// DEVIATE M68K-ATOMIC-INLINE-FRONTEND (owner m68k, review 2027-01-31): clang's
/// M68k target info sets no `MaxAtomicInlineWidth`, so an `_Atomic` access
/// reaches the module as the generic `__atomic_load(size, src, dst, order)` /
/// `__atomic_store(size, dst, src, order)` call; CGAtomic inlines it where the
/// size fits the target's lock-free width. Each such call of at most `native`
/// bits becomes the atomic load or store of its order (a constant `__ATOMIC_*`,
/// else `seq_cst`) through a temporary, as CGAtomic's lock-free path emits.
pub fn generic_accesses_inlined(
    module: &mut Module,
    native: u32,
) -> Result<(), String> {
    let Some(layout) = module.datalayout.as_deref().and_then(|text| crate::datalayout::DataLayout::parse(text).ok())
    else {
        return Ok(());
    };
    let mut found: Vec<(usize, InstId, bool, u32)> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            let Some(callee) = crate::memory::callee(&module.context, function, inst) else { continue };
            let load = match module.globals[callee.0 as usize].name.as_deref() {
                Some("__atomic_load") => true,
                Some("__atomic_store") => false,
                _ => continue,
            };
            let operands = &function.instruction(inst).operands;
            let Some(&Operand::Constant(size)) = operands.first() else { continue };
            let crate::context::ConstantKind::Int(bytes) = module.context.get(size).kind else { continue };
            let bits = u32::try_from(bytes).unwrap_or(u32::MAX).saturating_mul(8);
            if operands.len() != 5 || !matches!(bits, 8 | 16 | 32) || bits > native {
                continue;
            }
            // the access the selector would make of any `iN` load: the address
            // must be as aligned as the layout's ABI alignment of
            // `iN` (an odd address is an address error on a 68000), and a
            // pointer whose alignment is not known keeps the call
            let needed = layout.align(&module.context.types, module.context.types.int(bits));
            let pointer = |at: usize| operands[at];
            if known_alignment(module, function, pointer(1), &layout) < needed
                || known_alignment(module, function, pointer(2), &layout) < needed
            {
                continue;
            }
            found.push((at, inst, load, bits));
        }
    }
    for (at, inst, load, bits) in found {
        let ty = module.context.types.int(bits);
        let order = match function_of(module, at).instruction(inst).operands[3] {
            Operand::Constant(order) => match module.context.get(order).kind {
                crate::context::ConstantKind::Int(order) => Some(order),
                _ => None,
            },
            _ => None,
        };
        let ordering = c_order(order, load);
        let atomic =
            |kind| Opcode::Atomic(AtomicInfo { kind, ordering, single_thread: false, volatile: false, align: None });
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let operands = function.instruction(inst).operands.clone();
        let void = function.instruction(inst).ty;
        let (from, to) = if load { (operands[1], operands[2]) } else { (operands[2], operands[1]) };
        let read = if load { atomic(AtomicKind::Load) } else { Opcode::Load { align: None, volatile: false } };
        let value = function.create_instruction(read, ty, vec![from], Flags::default(), None);
        function.insert(value, crate::edit::Position::Before(inst)).map_err(|why| why.to_string())?;
        let Some(result) = function.instruction(value).result else { continue };
        let write = if load { Opcode::Store { align: None, volatile: false } } else { atomic(AtomicKind::Store) };
        let stored = function.create_instruction(write, void, vec![Operand::Value(result), to], Flags::default(), None);
        function.insert(stored, crate::edit::Position::Before(inst)).map_err(|why| why.to_string())?;
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    Ok(())
}

fn function_of(
    module: &Module,
    at: usize,
) -> &crate::module::Function {
    let GlobalKind::Function(function) = &module.globals[at].kind else { unreachable!("found in a function") };
    function
}

/// The ordering of a C `__ATOMIC_*` order (`AtomicExpr::getOrdering`): one
/// that is not a constant, or not valid for the access, is `seq_cst` and
/// `monotonic` as CGAtomic's switch has them.
fn c_order(
    order: Option<u128>,
    load: bool,
) -> AtomicOrdering {
    match (order, load) {
        (None, _) | (Some(5), _) => AtomicOrdering::SeqCst,
        (Some(1 | 2), true) => AtomicOrdering::Acquire,
        (Some(3), false) => AtomicOrdering::Release,
        _ => AtomicOrdering::Monotonic,
    }
}

/// The alignment `generic_accesses_inlined` can prove of `pointer`: a global
/// variable's, or a local's; 0 for any other pointer (a parameter, a pointer
/// loaded or stepped).
fn known_alignment(
    module: &Module,
    function: &crate::module::Function,
    pointer: Operand,
    layout: &crate::datalayout::DataLayout,
) -> u64 {
    let types = &module.context.types;
    match pointer {
        Operand::Constant(id) => match &module.context.get(id).kind {
            crate::context::ConstantKind::Global(global) => match &module.globals[global.0 as usize].kind {
                GlobalKind::Variable(variable) => variable.align.unwrap_or_else(|| layout.align(types, variable.ty)),
                _ => 0,
            },
            _ => 0,
        },
        Operand::Value(value) => function
            .walk()
            .find_map(|(_, inst)| {
                let instruction = function.instruction(inst);
                match instruction.opcode {
                    Opcode::Alloca { allocated, align, .. } if instruction.result == Some(value) => {
                        Some(align.unwrap_or_else(|| layout.align(types, allocated)))
                    }
                    _ => None,
                }
            })
            .unwrap_or(0),
        _ => 0,
    }
}

/// `LowerAtomicPass`, which a target without atomics runs before selection
/// (wasm without the `atomics` feature): an atomic load or store is a plain
/// one, a fence is nothing. A read-modify-write and a compare-exchange are
/// refused until the pass's expansion into a load, an operation and a store is
/// translated.
pub fn lowered_single_thread(module: &mut Module) -> Result<(), String> {
    let mut found: Vec<(usize, InstId, AtomicInfo)> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            if let Opcode::Atomic(info) = function.instruction(inst).opcode {
                found.push((at, inst, info));
            }
        }
    }
    for (at, inst, info) in found {
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let instruction = function.instruction(inst).clone();
        let plain = match info.kind {
            // the instruction selector's compiler barrier
            AtomicKind::Fence => continue,
            AtomicKind::Load => Opcode::Load { align: info.align, volatile: info.volatile },
            AtomicKind::Store => Opcode::Store { align: info.align, volatile: info.volatile },
            _ => return Err(format!("`{}` is not lowered without atomics yet", kind_name(info.kind))),
        };
        let made =
            function.create_instruction(plain, instruction.ty, instruction.operands.clone(), Flags::default(), None);
        function.insert(made, crate::edit::Position::Before(inst)).map_err(|why| why.to_string())?;
        if let (Some(old), Some(new)) = (instruction.result, function.instruction(made).result) {
            function.replace_all_uses_with(old, Operand::Value(new));
        }
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "atomic_tests.rs"]
mod tests;
