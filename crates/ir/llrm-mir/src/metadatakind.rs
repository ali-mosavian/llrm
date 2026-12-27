//! A metadata kind (`tbaa`, `dbg`, `prof`): the name an instruction's
//! attachment goes by.
//!
//! LLVM's
//! [`LLVMContext::getMDKindID`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/IR/LLVMContext.h#L131)
//! numbers the kinds, so that copying an instruction copies no name. Here the
//! name is kept once for the process and pointed at: it compares, orders and
//! hashes as its text does.

use std::sync::{LazyLock, Mutex};

use crate::hash::HashSet;

/// A kind's name, copied as a pointer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetadataKind(&'static str);

/// Every name asked for: a program uses a few dozen, and they are never freed.
static NAMES: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Default::default);

impl MetadataKind {
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

impl From<&str> for MetadataKind {
    fn from(name: &str) -> Self {
        let mut names = NAMES.lock().expect("no holder panics");
        Self(names.get(name).copied().unwrap_or_else(|| {
            let kept: &'static str = Box::leak(name.into());
            names.insert(kept);
            kept
        }))
    }
}

impl std::ops::Deref for MetadataKind {
    type Target = str;

    fn deref(&self) -> &str {
        self.0
    }
}

impl PartialEq<str> for MetadataKind {
    fn eq(
        &self,
        other: &str,
    ) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for MetadataKind {
    fn eq(
        &self,
        other: &&str,
    ) -> bool {
        self.0 == *other
    }
}

impl std::fmt::Debug for MetadataKind {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.0, f)
    }
}

impl std::fmt::Display for MetadataKind {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::MetadataKind;

    /// What reads a kind (printing, digests, sorted lists) read its name
    /// before: the output is the same only if a kind stands for its text.
    #[test]
    fn a_kind_compares_orders_and_hashes_as_its_name() {
        use std::hash::{BuildHasher, BuildHasherDefault};
        let names = ["tbaa", "dbg", "range", "tbaa.struct", ""];
        let hasher = BuildHasherDefault::<crate::hash::Fx>::default();
        for a in names {
            let kind = MetadataKind::from(a);
            assert_eq!(hasher.hash_one(kind), hasher.hash_one(a));
            assert_eq!((kind.to_string(), format!("{kind:?}")), (a.to_string(), format!("{a:?}")));
            for b in names {
                assert_eq!(kind.cmp(&b.into()), a.cmp(b));
                assert_eq!(kind == b, a == b);
            }
        }
    }
}
