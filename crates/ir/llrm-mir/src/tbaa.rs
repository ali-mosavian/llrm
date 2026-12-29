//! The type tree of a module's `!tbaa` metadata: for a type node, the names of
//! its ancestors, nearest first, the root last, read when first asked for.
//! LLVM's TypeBasedAA reads the same parent links; two accesses are apart only
//! when their types share a root and neither is an ancestor of the other.

use std::cell::RefCell;
use std::rc::Rc;

use crate::hash::HashMap;
use crate::module::{MetadataId, MetadataNode, MetadataOperand};

/// What an access's type node says: its name, and its ancestry, empty where it
/// has none.
type Type = (Option<Rc<str>>, Rc<[String]>);

/// The type nodes of `nodes`, each read once and shared: asking again is a
/// count, not a copy of its strings.
#[derive(Clone, Debug, Default)]
pub struct Tbaa {
    nodes: Rc<Vec<MetadataNode>>,
    read: RefCell<HashMap<usize, Type>>,
}

impl PartialEq for Tbaa {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        self.nodes == other.nodes
    }
}

thread_local! {
    static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many type trees this thread has built, for a test that none is built per
/// access.
pub fn built() -> usize {
    BUILT.with(std::cell::Cell::get)
}

/// How many type nodes this thread's trees have read, for a test that a tree
/// reads those it is asked of and no other.
pub fn read() -> usize {
    READ.with(std::cell::Cell::get)
}

impl Tbaa {
    pub fn of(nodes: Rc<Vec<MetadataNode>>) -> Self {
        BUILT.with(|built| built.set(built.get() + 1));
        Self { nodes, read: RefCell::default() }
    }

    /// Whether this is the tree of `nodes`, the same list.
    pub fn is_of(
        &self,
        nodes: &Rc<Vec<MetadataNode>>,
    ) -> bool {
        Rc::ptr_eq(&self.nodes, nodes)
    }

    /// The ancestors of the access type tag `tag` of `metadata` names, nearest
    /// first, the root last.
    pub fn lineage_of_tag(
        &self,
        metadata: &[MetadataNode],
        tag: MetadataId,
    ) -> Rc<[String]> {
        self.of_tag(metadata, tag).1
    }

    /// The name of the access type `tag` names.
    pub fn name_of_tag(
        &self,
        metadata: &[MetadataNode],
        tag: MetadataId,
    ) -> Option<Rc<str>> {
        self.of_tag(metadata, tag).0
    }

    fn of_tag(
        &self,
        metadata: &[MetadataNode],
        tag: MetadataId,
    ) -> Type {
        let Some(ty) = type_of_tag(metadata, tag) else { return Type::default() };
        self.read
            .borrow_mut()
            .entry(ty)
            .or_insert_with(|| {
                READ.with(|read| read.set(read.get() + 1));
                (name(&self.nodes, ty).map(Rc::from), ancestors(&self.nodes, ty).into())
            })
            .clone()
    }

    /// `lineage_of_tag` where there is no tree.
    pub fn chain(
        metadata: &[MetadataNode],
        tag: MetadataId,
    ) -> Vec<String> {
        type_of_tag(metadata, tag).map_or_else(Vec::new, |ty| ancestors(metadata, ty))
    }
}

/// The type node access tag `tag` names.
fn type_of_tag(
    metadata: &[MetadataNode],
    tag: MetadataId,
) -> Option<usize> {
    match metadata.get(tag.0 as usize)?.operands.first()? {
        MetadataOperand::Node(ty) => Some(ty.0 as usize),
        _ => None,
    }
}

/// The name of type node `at`: its first operand.
fn name(
    metadata: &[MetadataNode],
    at: usize,
) -> Option<&str> {
    match metadata.get(at)?.operands.first()? {
        MetadataOperand::String(name) => Some(name.as_str()),
        _ => None,
    }
}

/// The names of the ancestors of type node `at`, walked up from it, so that
/// asking costs its depth and not the module's metadata.
fn ancestors(
    metadata: &[MetadataNode],
    mut at: usize,
) -> Vec<String> {
    let mut names = Vec::new();
    // A type has no more ancestors than the module has nodes.
    while names.len() <= metadata.len() {
        let Some(MetadataOperand::Node(parent)) = metadata.get(at).and_then(|node| node.operands.get(1)) else {
            break;
        };
        at = parent.0 as usize;
        let Some(name) = name(metadata, at) else { break };
        names.push(name.to_owned());
    }
    names
}
