//! A number for the metadata a node reaches, for a result kept by what it was
//! made from: a node added past those a body names leaves the body's number as
//! it was.
//!
//! # Used by
//! `llrm_transforms::reuse` (a function pipeline's run) and
//! `llrm_codegen::backend::reuse` (a function's lowering).

use std::hash::{Hash, Hasher};

/// The nodes of a module numbered from the first. New ones are added after
/// those there, so what names none past some node reads only up to it.
#[derive(Default)]
pub struct Nodes {
    /// The last node one up to this names, or this.
    last: Vec<usize>,
    /// A number for the nodes up to this.
    number: Vec<u64>,
}

impl Nodes {
    /// Each node by what it says and the nodes it names, in order.
    pub fn of<T: Hash, N: IntoIterator<Item = usize>>(nodes: impl IntoIterator<Item = (T, N)>) -> Self {
        let mut all = Self::default();
        let (mut hasher, mut last) = (crate::hash::Fx::default(), 0);
        for (at, (says, named)) in nodes.into_iter().enumerate() {
            says.hash(&mut hasher);
            last = named.into_iter().chain([at, last]).max().unwrap_or(at);
            all.last.push(last);
            all.number.push(hasher.finish());
        }
        all
    }

    pub fn len(&self) -> usize {
        self.number.len()
    }

    pub fn is_empty(&self) -> bool {
        self.number.is_empty()
    }

    /// A number for the nodes up to `at` and all they name; none for a node
    /// that is not there.
    pub fn to(
        &self,
        mut at: usize,
    ) -> Option<u64> {
        while *self.last.get(at)? > at {
            at = self.last[at];
        }
        Some(self.number[at])
    }
}

#[cfg(test)]
mod tests {
    use super::Nodes;

    /// A node may name one after it, which is read with it.
    #[test]
    fn a_node_is_numbered_with_the_later_ones_it_names() {
        let to = |second: &str, third: &str, at| Nodes::of([("a", vec![1]), (second, vec![]), (third, vec![])]).to(at);
        assert_eq!(to("b", "c", 0), to("b", "other", 0), "it names none past the second");
        assert_ne!(to("b", "c", 0), to("other", "c", 0));
        assert_ne!(to("b", "c", 2), to("b", "other", 2));
        assert_eq!(to("b", "c", 3), None);
    }
}
