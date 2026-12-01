//! arm64's use of the shared memo of lowered functions
//! (`llrm_codegen::backend::reuse`): a function is taken from an earlier build
//! of the compile where its IR, the module around it, the divide setting, the
//! pricing and every callee record it read (`crate::ipra`) are unchanged.

use std::rc::Rc;

use llrm_codegen::backend::reuse::{self, Key};

use crate::emit::Function;
use crate::ipra::{Read, Written};
use crate::trial::Priced;

/// A lowering: the function, what a call to it destroys, and its price share.
pub type Lowering = (Function, Written, Option<Priced>);

/// The lowerings of one compile.
pub type Memo = reuse::Memo<Lowering, Read>;

/// The function `name`, printed `text` in a module whose surroundings print
/// `surroundings`, from `memo` or lowered by `lower`; a taken one adds its
/// price share again.
pub fn lowered(
    memo: &Memo,
    name: &str,
    text: String,
    surroundings: &Rc<str>,
    lower: impl FnOnce() -> Result<Lowering, String>,
) -> Result<(Function, Written), String> {
    let settings = format!("divides_kept {} pricing {}", crate::trial::divides_kept(), crate::trial::pricing());
    let key = Key { text, surroundings: surroundings.clone(), settings };
    let got = memo.lowered(
        name,
        key,
        |(callee, then)| crate::ipra::still(callee, then),
        |one, other| one.0 == other.0 && one.1 == other.1,
        || {
            let (lowering, reads) = crate::ipra::reading(lower);
            Ok((lowering?, reads))
        },
    )?;
    if got.taken
        && let Some(priced) = &got.made.2
    {
        crate::trial::note(priced);
    }
    Ok((got.made.0, got.made.1))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use super::{Memo, lowered};
    use crate::emit::Function;

    fn function() -> Function {
        Function {
            symbol: "f".to_owned(),
            binding: llrm_object::Binding::Public,
            blocks: Vec::new(),
            variables: Vec::new(),
            pool: Vec::new(),
            tables: Vec::new(),
            unwind: false,
            dead_ends: Vec::new(),
            block_symbols: Vec::new(),
        }
    }

    /// A caller's printed IR says nothing of what its callee writes: a callee
    /// whose record changed lowered its caller with the stale clobbers.
    #[test]
    fn a_caller_is_lowered_again_where_its_callees_record_changed() {
        let memo = Memo::default();
        let lowerings = Cell::new(0);
        let surroundings: std::rc::Rc<str> = "".into();
        let lower = || {
            lowerings.set(lowerings.get() + 1);
            let _ = crate::ipra::known("g");
            Ok((function(), Arc::new(BTreeSet::new()), None))
        };
        crate::ipra::clear();
        crate::ipra::record("g", Arc::new(BTreeSet::new()));
        lowered(&memo, "f", "call @g".to_owned(), &surroundings, lower).unwrap();
        lowered(&memo, "f", "call @g".to_owned(), &surroundings, lower).unwrap();
        assert_eq!(lowerings.get(), 1, "premise: the same inputs are taken");
        crate::ipra::record("g", Arc::new(BTreeSet::from([crate::lir_view::id(crate::lir_view::Class::Gpr, 9)])));
        lowered(&memo, "f", "call @g".to_owned(), &surroundings, lower).unwrap();
        assert_eq!(lowerings.get(), 2, "the caller was taken over a callee whose record changed");
    }
}
