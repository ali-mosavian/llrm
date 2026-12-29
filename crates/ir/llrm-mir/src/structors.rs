//! `llvm.global_ctors` and `llvm.global_dtors`: the functions the loader calls
//! before `main` and after it.

/// One of the two lists.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Structors {
    Constructors,
    Destructors,
}

impl Structors {
    /// The priority of an entry that asks for none.
    pub const DEFAULT_PRIORITY: u32 = u16::MAX as u32;

    /// The list the global `name` is.
    pub fn of(name: &str) -> Option<Self> {
        match name {
            "llvm.global_ctors" => Some(Self::Constructors),
            "llvm.global_dtors" => Some(Self::Destructors),
            _ => None,
        }
    }

    /// The ELF section of the functions of `priority`: one each, which the
    /// linker orders over the whole program (`getStaticStructorSection`).
    pub fn section(
        self,
        priority: u32,
    ) -> String {
        let stem = match self {
            Self::Constructors => ".init_array",
            Self::Destructors => ".fini_array",
        };
        if priority == Self::DEFAULT_PRIORITY { stem.to_owned() } else { format!("{stem}.{priority}") }
    }
}
