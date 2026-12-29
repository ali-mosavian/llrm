//! What a file of a link says of the symbols other files may see, whatever
//! its format: what the readers (ELF, OMF) return and symbol resolution takes.

use crate::Visibility;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub state: State,
    pub visibility: Visibility,
}

impl Symbol {
    /// A symbol of a format, or a definition, that states no visibility.
    pub fn plain(
        name: String,
        state: State,
    ) -> Self {
        Self { name, state, visibility: Visibility::Default }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    /// The file uses it. One that every file uses weakly may stay undefined,
    /// and brings in no library member.
    Undefined { weak: bool },
    /// The file defines it; a definition that is not weak replaces a weak one.
    Defined { weak: bool },
    /// Uninitialised storage: the largest of its name is taken, unless a file
    /// defines the symbol.
    Common { size: u64, align: u64 },
}

impl State {
    pub fn is_undefined(self) -> bool {
        matches!(self, Self::Undefined { .. })
    }
}
