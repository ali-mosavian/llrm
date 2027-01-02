//! MIR: a subset of LLVM IR (`docs/architecture/rich-mir.md`). Its text is
//! LLVM's assembly language and its in-memory form LLVM's object model,
//! held in arenas addressed by id.

pub mod alias;
pub mod apfloat;
pub mod apint;
pub mod arena;
#[cfg(test)]
mod arena_tests;
pub mod atomic;
pub mod blockfrequency;
pub mod blocklist;
pub mod blockorder;
mod bodymemo;
pub mod build;
pub mod callgraph;
pub mod callprice;
pub mod codemetrics;
pub mod constantfolding;
pub mod constantfolding_dump;
pub mod constantfprange;
pub mod constantrange;
pub mod constfold;
pub mod constraintsystem;
pub mod context;
pub mod counts;
pub mod cursor;
pub mod cycleinfo;
pub mod datalayout;
pub mod dbgimport;
pub mod debuginfo;
pub mod decimal;
pub mod dense;
pub mod depends;
pub mod domtree;
pub mod domtree_address;
pub mod domtree_updater;
pub mod dumpdir;
pub mod edit;
pub mod facts;
#[cfg(test)]
mod facts_coverage;
mod facts_rewrite;
pub mod footprint;
pub mod forest;
pub mod fp128;
pub mod fp80;
pub mod fpclass;
pub mod hash;
pub mod idf;
pub mod image;
pub mod inline;
pub mod instructioncost;
pub mod interpret;
mod intrinsic_attrs;
pub mod intrinsics;
pub mod jumpmerge;
pub mod knownbits;
pub mod knownfpclass;
pub mod lazyvalueinfo;
pub mod lexer;
pub mod libfunc;
pub mod lint;
pub mod loopinfo;
pub mod lowering;
pub mod lvidump;
pub mod memory;
pub mod metadatakind;
pub mod module;
pub mod nodes;
pub mod opcode;
pub mod parse;
pub mod passes;
pub mod print;
pub mod program;
pub mod scalarevolution;
pub mod shared;
pub mod shufflemask;
pub mod simplify;
pub mod spaces;
pub mod splice;
pub mod stated;
pub mod structors;
pub mod target;
pub mod tbaa;
pub mod touched;
pub mod tti;
pub mod types;
pub mod uselist;
pub mod uselistorder;
pub mod valuelattice;
pub mod valuetracking;
pub mod verify;

pub use context::{Constant, ConstantExpr, ConstantId, ConstantKind, Context, GlobalId};
pub use edit::Position;
pub use lexer::ParseError;
pub use module::{
    Alias, Block, BlockId, Change, DebugRecord, DebugWhat, DwOp, Function, GlobalKind, GlobalValue, GlobalVariable,
    InstId, Instruction, Linkage, Metadata, MetadataId, MetadataNode, MetadataOperand, Module, Operand, UnnamedAddr,
    Use, ValueData, ValueDef, ValueId, Visibility,
};
pub use opcode::{Attribute, BinaryOp, CallInfo, CastOp, Clause, Flags, FloatPredicate, IntPredicate, Opcode, Tail};
pub use types::{FloatKind, Type, TypeId, Types};

#[cfg(test)]
mod apfloat_tests;
#[cfg(test)]
mod build_tests;
#[cfg(test)]
mod constantfolding_tests;
#[cfg(test)]
mod constantfprange_tests;
#[cfg(test)]
mod constantrange_tests;
#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod fp128_tests;
#[cfg(test)]
mod fpclass_tests;
#[cfg(test)]
mod golden_dump;
#[cfg(test)]
mod interpret_tests;
#[cfg(test)]
mod knownbits_tests;
#[cfg(test)]
mod knownfpclass_tests;
#[cfg(test)]
mod lazyvalueinfo_tests;
#[cfg(test)]
mod lint_tests;
#[cfg(test)]
mod loopinfo_tests;
#[cfg(test)]
mod memory_classifier_tests;
#[cfg(test)]
mod pass_tests;
#[cfg(test)]
mod program_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod touched_tests;
#[cfg(test)]
mod valuetracking_tests;
#[cfg(test)]
mod visibility_tests;
