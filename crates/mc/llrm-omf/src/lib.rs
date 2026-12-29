//! OMF object files: records, the code segment as a module, CodeView debug
//! info.

pub mod addends;
mod body;
pub mod codeview;
pub mod cv4;
pub mod cv4info;
pub mod cvinfo;
pub mod cvwrite;
pub mod ir;
pub mod library;
pub mod module;
pub mod omf;
pub mod symbols;
pub mod td;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod write;
