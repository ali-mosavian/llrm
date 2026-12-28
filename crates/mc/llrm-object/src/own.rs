//! Which definitions an object writes in a section of their own
//! (`-ffunction-sections`, `-fdata-sections`), so that a linker drops each one
//! nothing refers to.
//!
//! The code that lays an object out asks [`OwnSections`] and names the
//! definition in [`crate::Section::title`]; the format's writer spells the
//! section from it (ELF's `.text.f`). Neither knows the flags.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OwnSections {
    /// Each function, and with it the jump tables only it reads
    /// (`getSectionForJumpTable`): one left in `.rodata` keeps the function.
    pub functions: bool,
    /// Each global. The mergeable constants stay together, as the linker
    /// finds equal ones by their section (`selectELFSectionForGlobal`).
    pub data: bool,
}

impl OwnSections {
    /// Takes `flag` if it is one of these, as clang spells them; whether it
    /// was.
    pub fn take(
        &mut self,
        flag: &str,
    ) -> bool {
        match flag {
            "-ffunction-sections" => self.functions = true,
            "-fno-function-sections" => self.functions = false,
            "-fdata-sections" => self.data = true,
            "-fno-data-sections" => self.data = false,
            _ => return false,
        }
        true
    }
}

/// The definitions of one object that have a section of their own: those the
/// flags name, and each one the linker must keep, so that it keeps no other
/// (`selectELFSectionForGlobal`).
#[derive(Clone, Copy, Debug)]
pub struct Apart<'a> {
    pub own: OwnSections,
    /// The symbols `llvm.used` names.
    pub retained: &'a BTreeSet<String>,
}

impl Apart<'_> {
    /// Every definition in its role's section.
    pub const NONE: Self = Self { own: OwnSections { functions: false, data: false }, retained: &BTreeSet::new() };

    pub fn function(
        &self,
        name: &str,
    ) -> bool {
        self.own.functions || self.retained.contains(name)
    }

    pub fn data(
        &self,
        name: &str,
    ) -> bool {
        self.own.data || self.retained.contains(name)
    }
}

#[cfg(test)]
mod tests {
    use super::OwnSections;

    #[test]
    fn the_last_flag_of_a_kind_decides_and_another_is_left() {
        let mut own = OwnSections::default();
        for flag in ["-ffunction-sections", "-fdata-sections", "-fno-function-sections"] {
            assert!(own.take(flag), "{flag}");
        }
        assert!(!own.take("-fdata-section"));
        assert_eq!(own, OwnSections { functions: false, data: true });
    }
}
