//! ON ERROR in MIR, as both frontends mark it for the backend.
//!
//! A function with an error handler has the personality `PERSONALITY`. Each
//! call in it that may raise an error while trapping is on is an invoke to
//! its one landing pad, where the handler starts, and the pad's selector is
//! ERR. `ONERROR`, `void (i1)`, turns trapping on or off for the module's
//! handler, `ONLOCALERROR` for the procedure's own, which the runtime keeps
//! in its frame and forgets when it returns. The handler runs
//! with it off, so an error it raises ends the program, as the runtime ends
//! one raised inside its own handler: the pad turns it off first, and each
//! RESUME back on for the handler ON ERROR GOTO last named.
//! RESUME is the frontend's own control flow from the handler back to a
//! statement, and ERL the faulting statement's line, read from a table by
//! the same number. The backend's prepare step makes this what the runtime
//! runs.

use llrm_mir::build::Builder;
use llrm_mir::opcode::{Attribute, BASIC, CastOp, Flags};
use llrm_mir::{
    Constant, ConstantId, ConstantKind, GlobalId, GlobalKind, GlobalVariable, Linkage, Module, Operand, Type, TypeId,
};

pub const PERSONALITY: &str = "llrm.qb.personality";
pub const ONERROR: &str = "llrm.qb.onerror";
pub const ONLOCALERROR: &str = "llrm.qb.onlocalerror";
/// The flag on a declaration whose effect belongs to the frame that runs the
/// call (the runtime keeps the registration of that frame), so a body that
/// makes the call is not copied into another frame: like `returns_twice` for
/// `setjmp`, which `CallAnalyzer::visitCallBase` and `isInlineViable` read.
pub const FRAME_BOUND: &str = "frame_bound";
/// Hands one of the function's variables to the runtime: its handler reads
/// the frame's variables whenever a call raises, so no pass may keep one in a
/// register across a call (D-EH1: the pin says `llvm.localescape`).
pub const FRAME: &str = "llrm.qb.frame";
/// ERR outside the handler: the runtime's error number.
pub const ERR: &str = "llrm.qb.B$FERR";

/// What a handled function's code refers to.
#[derive(Clone, Copy, Debug)]
pub struct Handled {
    /// `ONERROR`, or `ONLOCALERROR` for a procedure's own handler.
    pub onerror: ConstantId,
    pub onerror_type: TypeId,
    /// The landing pad's type, `{ptr, i32}`.
    pub pad: TypeId,
    /// Each numbered site's line, by its number: `[n x i16]`, and its type;
    /// none where no site has a line, ERL being 0 there.
    pub lines: Option<(ConstantId, TypeId)>,
    /// `FRAME`, and its type.
    pub frame: (ConstantId, TypeId),
}

/// Gives `function` the personality, declares ON ERROR GOTO -- ON LOCAL
/// ERROR GOTO where `local` -- and keeps `lines`, each site's BASIC
/// line in the order a site numbers them.
pub fn handled(
    module: &mut Module,
    far: u32,
    function: GlobalId,
    lines: &[i64],
    local: bool,
) -> Result<Handled, String> {
    let name = module.global(function).name.owned().unwrap_or_default();
    let i16 = module.context.types.int(16);
    let lines = if lines.iter().all(|&line| line as u16 == 0) {
        None
    } else {
        let table = module.context.types.intern(Type::Array { element: i16, count: lines.len() as u64 });
        let members = lines.iter().map(|&line| module.context.int(i16, i128::from(line as u16 as i16))).collect();
        let initializer = module.context.constant(Constant { ty: table, kind: ConstantKind::Aggregate(members) });
        let variable = GlobalVariable {
            externally_initialized: false,
            ty: table,
            constant: true,
            initializer: Some(initializer),
            align: None,
            align_if_free: None,
        };
        let lines = module.add_variable(&format!("$QB$ERL${name}"), variable, Linkage::Internal)?;
        Some((module.reference(lines), table))
    };
    let types = &mut module.context.types;
    let (void, flag, i32, ptr) = (types.void(), types.int(1), types.int(32), types.ptr(0));
    let personality_type = types.intern(Type::Function { returns: i32, parameters: Vec::new(), variadic: true });
    let onerror_type = types.intern(Type::Function { returns: void, parameters: vec![flag], variadic: false });
    let pad = types.intern(Type::Struct { fields: vec![ptr, i32], packed: false });
    let personality = declared(module, far, PERSONALITY, personality_type, 0, &[])?;
    let onerror = declared(
        module,
        far,
        if local { ONLOCALERROR } else { ONERROR },
        onerror_type,
        BASIC,
        &["nounwind", FRAME_BOUND],
    )?;
    let frame_type =
        module.context.types.intern(Type::Function { returns: void, parameters: vec![ptr], variadic: false });
    let frame = declared(module, far, FRAME, frame_type, BASIC, &["nounwind"])?;
    let GlobalKind::Function(handled) = &mut module.globals[function.0 as usize].kind else {
        return Err("a handler outside a function".to_owned());
    };
    handled.personality = Some(personality);
    Ok(Handled { onerror, onerror_type, pad, lines, frame: (frame, frame_type) })
}

/// The slot keeping the number of the handler ON ERROR GOTO last named, 0
/// for none; made in the entry block, which is current.
pub fn active(b: &mut Builder) -> Operand {
    let i16 = b.context.types.int(16);
    let slot = b.alloca(i16, "active");
    let none = b.int(16, 0);
    b.store(none, slot, false);
    slot
}

/// The module's slot keeping the number of the handler ON ERROR GOTO last
/// named in its body, 0 for none.
pub fn active_global(module: &mut Module) -> Result<ConstantId, String> {
    let i16 = module.context.types.int(16);
    let none = module.context.int(i16, 0);
    let global = module.add_variable(
        "$QB$ACTIVE",
        GlobalVariable {
            externally_initialized: false,
            ty: i16,
            constant: false,
            initializer: Some(none),
            align: None,
            align_if_free: None,
        },
        Linkage::Internal,
    )?;
    Ok(module.reference(global))
}

/// The module's slot keeping the line of the last error the module
/// handler took, 0 for none: ERL outside the handler. The runtime's own
/// knows no line of the recompiled code.
pub fn last_erl_global(module: &mut Module) -> Result<ConstantId, String> {
    let i16 = module.context.types.int(16);
    let none = module.context.int(i16, 0);
    let global = module.add_variable(
        "$QB$ERL",
        GlobalVariable {
            externally_initialized: false,
            ty: i16,
            constant: false,
            initializer: Some(none),
            align: None,
            align_if_free: None,
        },
        Linkage::Internal,
    )?;
    Ok(module.reference(global))
}

/// ON ERROR GOTO the handler numbered `handler`, 0 for none. Inside the
/// handler trapping stays off until RESUME turns on what this names; there
/// ON ERROR GOTO 0 also raises the error handled again, which ends the program.
pub fn goto(
    b: &mut Builder,
    handled: &Handled,
    active: Operand,
    handler: u16,
    inside: bool,
) -> Result<(), String> {
    let number = b.int(16, i128::from(handler));
    b.store(number, active, false);
    if inside {
        return Ok(());
    }
    let on = b.int(1, i128::from(handler != 0));
    b.call_as(BASIC, handled.onerror_type, Operand::Constant(handled.onerror), &[on], "");
    Ok(())
}

/// The pad's first act: trapping off while the handler runs.
pub fn landed(
    b: &mut Builder,
    handled: &Handled,
) {
    let off = b.int(1, 0);
    b.call_as(BASIC, handled.onerror_type, Operand::Constant(handled.onerror), &[off], "");
}

/// Before RESUME: trapping on again. A handler is named there: trapping was
/// on to land, and ON ERROR GOTO 0 inside the handler never gets here.
pub fn resuming(
    b: &mut Builder,
    handled: &Handled,
) {
    let on = b.int(1, 1);
    b.call_as(BASIC, handled.onerror_type, Operand::Constant(handled.onerror), &[on], "");
}

/// ERL in the handler: the line of the statement numbered at `site`, as
/// `returns`.
pub fn erl(
    b: &mut Builder,
    handled: &Handled,
    site: Operand,
    returns: TypeId,
) -> Operand {
    let i16 = b.context.types.int(16);
    let zero = b.int(16, 0);
    let Some((table, ty)) = handled.lines else {
        return if returns == i16 { zero } else { b.cast(CastOp::ZExt, zero, returns, "") };
    };
    let number = b.load(i16, site, false, "");
    let at = b.gep(ty, Operand::Constant(table), &[zero, number], Flags::default(), "");
    let line = b.load(i16, at, false, "erl");
    if returns == i16 { line } else { b.cast(CastOp::ZExt, line, returns, "") }
}

/// ERR, `i16 ()`.
pub fn err(
    module: &mut Module,
    far: u32,
) -> Result<(ConstantId, TypeId), String> {
    let types = &mut module.context.types;
    let i16 = types.int(16);
    let ty = types.intern(Type::Function { returns: i16, parameters: Vec::new(), variadic: false });
    Ok((declared(module, far, ERR, ty, BASIC, &["nounwind"])?, ty))
}

fn declared(
    module: &mut Module,
    far: u32,
    name: &str,
    ty: TypeId,
    convention: u32,
    flags: &[&str],
) -> Result<ConstantId, String> {
    if let Some(one) = module.named(name) {
        return Ok(module.reference(one));
    }
    let id = module.add_function(name, ty, Linkage::External)?;
    let global = &mut module.globals[id.0 as usize];
    global.address_space = far;
    let GlobalKind::Function(function) = &mut global.kind else { unreachable!("a function") };
    function.calling_convention = convention;
    function.attrs.extend(flags.iter().map(|one| Attribute::Flag((*one).into())));
    Ok(module.reference(id))
}
