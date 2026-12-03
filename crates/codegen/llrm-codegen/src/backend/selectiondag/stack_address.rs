//! Near pointers into locals: which they are, and what a function may do with
//! one where SS need not be the data group's selector. That is an interrupt
//! handler, which runs on the interrupted program's stack and loads DS with the
//! data group: its locals are read through SS, and an address that leaves the
//! function's sight is refused, since a near pointer names no segment. Open
//! Watcom makes such addresses far (`__interrupt` sets `FLAG_FARSS`).

use llrm_mir::datalayout::DataLayout;
use llrm_mir::dense::IdSet;
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::module::{Function, InstId, Module, Operand, ValueDef, ValueId};
use llrm_mir::opcode::{CastOp, Opcode};
use llrm_mir::spaces::Spaces;
use llrm_mir::valuetracking::Query;
use llrm_mir::valuetracking::underlying::get_underlying_objects;

/// Whether `function`'s stack may be apart from the data its near pointers
/// reach.
pub fn apart(
    function: &Function,
    spaces: &Spaces,
) -> bool {
    function.calling_convention == llrm_mir::opcode::X86_INTR && spaces.stack != spaces.near
}

/// Whether every object `pointer` may point into is a local.
pub fn in_stack(
    module: &Module,
    function: &Function,
    layout: &DataLayout,
    pointer: Operand,
) -> bool {
    let objects = get_underlying_objects(&Query::new(module, function, layout), pointer, None, 0);
    !objects.is_empty()
        && objects.iter().all(|object| matches!(object, Operand::Value(value) if alloca(function, *value)))
}

fn alloca(
    function: &Function,
    value: ValueId,
) -> bool {
    matches!(
        function.value(value).def,
        ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Alloca { .. })
    )
}

/// Why a function that is [`apart`] cannot be selected: a local's address that
/// is no longer known to be one where it is read, naming the local and where it
/// goes.
pub fn refusal(
    module: &Module,
    function: &Function,
    layout: &DataLayout,
) -> Option<String> {
    // (a pointer, the local it was made from)
    let mut work: Vec<(ValueId, ValueId)> = function
        .walk()
        .filter_map(|(_, inst)| function.instruction(inst).result)
        .filter(|&value| alloca(function, value))
        .map(|value| (value, value))
        .collect();
    let mut seen = IdSet::<ValueId>::new();
    while let Some((value, local)) = work.pop() {
        for one in function.users(value) {
            let instruction = function.instruction(one.user);
            let joins = matches!(instruction.opcode, Opcode::Phi | Opcode::Select);
            let escape = match &instruction.opcode {
                Opcode::Load { .. } if one.index == 0 => continue,
                Opcode::Store { .. } if one.index == 1 => continue,
                // A cast to a far pointer or to the stack's space says SS.
                Opcode::ICmp(_) | Opcode::Cast(CastOp::AddrSpaceCast) => continue,
                Opcode::GetElementPtr { .. } | Opcode::Cast(CastOp::BitCast) | Opcode::Phi | Opcode::Select => None,
                _ if marker(module, function, one.user) => continue,
                Opcode::Store { .. } => Some("is stored".to_owned()),
                Opcode::Cast(_) => Some("is made an integer".to_owned()),
                Opcode::Ret => Some("is returned".to_owned()),
                _ => Some(
                    match llrm_mir::memory::callee(&module.context, function, one.user)
                        .and_then(|callee| module.global(callee).name.as_deref())
                    {
                        Some(callee) => format!("is passed to @{callee}"),
                        None => "is passed to a call".to_owned(),
                    },
                ),
            };
            let named = || match &function.value(local).name {
                Some(name) => format!("the local `{name}`"),
                None => "an unnamed local".to_owned(),
            };
            if let Some(escape) = escape {
                return Some(format!(
                    "in an interrupt handler the address of {} {escape} as a near pointer, which is read through DS",
                    named()
                ));
            }
            let Some(result) = instruction.result.filter(|&result| seen.insert(result)) else { continue };
            if joins && !in_stack(module, function, layout, Operand::Value(result)) {
                return Some(format!(
                    "in an interrupt handler a pointer is into {} or into data, which are in two segments",
                    named()
                ));
            }
            work.push((result, local));
        }
    }
    None
}

/// A call that only marks a local's lifetime.
fn marker(
    module: &Module,
    function: &Function,
    inst: InstId,
) -> bool {
    llrm_mir::memory::callee(&module.context, function, inst).is_some_and(|callee| {
        matches!(
            module.global(callee).intrinsic(),
            Some(Intrinsic::LifetimeStart | Intrinsic::LifetimeEnd)
        )
    })
}
