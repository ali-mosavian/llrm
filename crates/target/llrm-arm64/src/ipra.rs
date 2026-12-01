//! Interprocedural register use: a call to a function of the module destroys
//! the registers that function writes, not every caller-saved one.
//!
//! Translates LLVM's `RegUsageInfoCollector` (what each function leaves
//! different, recorded once it is allocated) and the use
//! `RegUsageInfoPropagate` gives it at the call (the call's register mask). The
//! pin has it off (`-enable-ipra`); GCC's `-fipa-ra` is on from -O1. Opt-in per
//! target (`Tti::interprocedural_register_use`).
//!
//! Functions are compiled callees first. A call inside a cycle of calls keeps
//! the convention's answer. So does a function's call to itself: a value kept
//! across it is in a register the function never writes (a callee-saved one),
//! and what the call destroys is already what the function writes.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use llrm_lir::registers::RegId;
use llrm_support::hash::HashMap;

use crate::lir_view::{Class, caller_saved, id};
use crate::mfunc::{Callee, MFunc, Op};

/// What a function writes of the registers its caller may not rely on.
pub type Written = Arc<BTreeSet<RegId>>;

/// One read of [`known`]: the name asked for and what it gave.
pub type Read = (String, Option<Written>);

thread_local! {
    static KNOWN: RefCell<HashMap<String, Written>> = RefCell::new(HashMap::default());
    static READS: RefCell<Option<Vec<Read>>> = const { RefCell::new(None) };
}

/// `body`'s value and every [`known`] it read: what a function's lowering
/// took from the functions it calls.
pub fn reading<T>(body: impl FnOnce() -> T) -> (T, Vec<Read>) {
    let outer = READS.with(|reads| reads.replace(Some(Vec::new())));
    let value = body();
    let reads = READS.with(|reads| reads.replace(outer)).unwrap_or_default();
    (value, reads)
}

/// Forgets every function; a compile of a new module starts here.
pub fn clear() {
    KNOWN.with(|known| known.borrow_mut().clear());
}

/// Records that calling `name` destroys `written`.
pub fn record(
    name: &str,
    written: Written,
) {
    KNOWN.with(|known| known.borrow_mut().insert(name.to_owned(), written));
}

/// Stops using what was recorded for `name`.
pub fn forget(name: &str) {
    KNOWN.with(|known| known.borrow_mut().remove(name));
}

/// What a call to `name` destroys, where it is known: an inline assembly block
/// destroys what its name says (the pin's `INLINEASM` has its clobbers as
/// implicit defs and no call mask); a function of the module what it wrote.
pub fn known(name: &str) -> Option<Written> {
    let found = lookup(name);
    READS.with(|reads| {
        if let Some(reads) = reads.borrow_mut().as_mut() {
            reads.push((name.to_owned(), found.clone()));
        }
    });
    found
}

/// Whether every read in `reads` gives what it gave then.
pub fn reads_again(reads: &[Read]) -> bool {
    reads.iter().all(|(name, then)| lookup(name) == *then)
}

fn lookup(name: &str) -> Option<Written> {
    asm_clobbers(name).or_else(|| KNOWN.with(|known| known.borrow().get(name).cloned()))
}

/// The registers the `llrm.a64.asm.*` block `name` declares it clobbers; its
/// outputs are defs of the call and its inputs are left as they were.
fn asm_clobbers(name: &str) -> Option<Written> {
    let block = llrm_mir::intrinsics::asm(name)?;
    let mut out = BTreeSet::new();
    for clobber in &block.clobbers {
        let (class, number) = match clobber.split_at(1) {
            ("x" | "w", digits) => (Class::Gpr, digits.parse::<u32>().ok()),
            ("v" | "d" | "s" | "h" | "b" | "q", digits) => (Class::Fpr, digits.parse::<u32>().ok()),
            _ => continue,
        };
        out.extend(number.map(|n| id(class, n)));
    }
    Some(Arc::new(out))
}

/// The registers `function`, allocated, leaves different for its caller: each
/// caller-saved one an operation defines, what the calls it makes destroy, and
/// `x16`/`x17`, which the lowerer and a linker veneer use without the
/// operations saying so.
pub fn written(function: &MFunc) -> Written {
    let all: BTreeSet<RegId> = caller_saved().into_iter().collect();
    let mut out: BTreeSet<RegId> = [id(Class::Gpr, 16), id(Class::Gpr, 17)].into_iter().collect();
    for block in &function.blocks {
        for op in &block.ops {
            let (defs, _) = op.defs_and_uses();
            for register in defs {
                let register = crate::lir_view::lir_id(register);
                if all.contains(&register) {
                    out.insert(register);
                }
            }
            let callee = match op {
                Op::Call { callee, .. } => Some(callee),
                Op::Return { tail: Some(callee), .. } => Some(callee),
                _ => None,
            };
            if let Some(callee) = callee {
                match callee {
                    Callee::Symbol(name) if *name == function.name => {}
                    Callee::Symbol(name) if known(name).is_some() => out.extend(known(name).unwrap().iter().copied()),
                    _ => out.extend(all.iter().copied()),
                }
            }
        }
    }
    Arc::new(out)
}
