//! `BodyMemo`: what was worked out from a function's body, kept by the function
//! until its next edit.

use std::cell::RefCell;

use crate::context::ConstantId;
use crate::module::Mark;

/// The state of a body an answer is of: its log, and the personality, which is
/// written past the log.
pub(crate) type BodyState = (Mark, Option<ConstantId>);

/// An answer and the state it is of. Not part of what a function is: a copy
/// starts with none and two functions compare equal whatever they hold.
pub(crate) struct BodyMemo<T>(RefCell<Option<(BodyState, T)>>);

impl<T: Clone> BodyMemo<T> {
    /// The answer for the body as it is `now`, from `make` where it was edited
    /// since the last ask.
    pub(crate) fn get(
        &self,
        now: BodyState,
        make: impl FnOnce() -> T,
    ) -> T {
        if let Some((of, held)) = &*self.0.borrow()
            && *of == now
        {
            return held.clone();
        }
        let made = make();
        *self.0.borrow_mut() = Some((now, made.clone()));
        made
    }
}

impl<T> Default for BodyMemo<T> {
    fn default() -> Self {
        Self(RefCell::new(None))
    }
}

impl<T> Clone for BodyMemo<T> {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl<T> PartialEq for BodyMemo<T> {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

impl<T> std::fmt::Debug for BodyMemo<T> {
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        out.write_str("BodyMemo")
    }
}
