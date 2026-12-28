//! The sections a program names (`__attribute__((section("NAME")))`).

use crate::Role;

/// The role of the section `name` for a global that is `constant` or not, and
/// `zero` or not: its own kind but for `.bss`, which holds nothing else
/// (`getELFKindForNamedSection`). A zeroed global in another section is stored
/// there (`isSuitableForBSS`).
pub fn role(
    name: &str,
    constant: bool,
    zero: bool,
) -> Role {
    if zero && (name == ".bss" || name.starts_with(".bss.")) {
        Role::Bss
    } else if constant {
        Role::ROData
    } else {
        Role::Data
    }
}

/// What the globals the program put in one section are.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contents {
    pub constant: bool,
    pub zero: bool,
}

impl Contents {
    /// Those of `self` and `other`: a section that holds both kinds is
    /// writable.
    pub fn with(
        self,
        other: Self,
    ) -> Self {
        Contents { constant: self.constant && other.constant, zero: self.zero && other.zero }
    }
}
