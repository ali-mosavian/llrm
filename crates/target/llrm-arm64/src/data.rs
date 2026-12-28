//! A module's global variables as sections of an object: their bytes, and the
//! relocations their pointers need. `llvm.global_ctors` and `llvm.global_dtors`
//! become tables of function pointers (`__mod_init_func`, `.init_array`);
//! `llvm.used` and `llvm.compiler.used` are not laid out.

use llrm_mir::datalayout::DataLayout;
/// A pointer in a global's bytes: where, to what, and the addend.
pub use llrm_mir::image::Reloc as DataReloc;
use llrm_mir::{Linkage, Module};
use llrm_object::Binding;

use crate::machine::Platform;

/// One global's contents.
pub struct Placed {
    pub name: String,
    pub binding: Binding,
    pub bytes: Vec<u8>,
    pub relocs: Vec<DataReloc>,
    pub align: usize,
    pub constant: bool,
    /// Only zeros: a section without contents holds it.
    pub zero: bool,
    /// The ELF section of a table of functions the loader calls. It has no
    /// symbol.
    pub loader_section: Option<String>,
}

/// How an object exports a global of `linkage`: not at all, or as a definition
/// another may replace.
pub fn binding_of(linkage: Linkage) -> Binding {
    match llrm_mir::image::Export::of(linkage) {
        llrm_mir::image::Export::Local => Binding::Local,
        llrm_mir::image::Export::Weak => Binding::Weak,
        llrm_mir::image::Export::Public => Binding::Public,
    }
}

pub fn symbol_name(
    platform: Platform,
    name: &str,
) -> String {
    // `\01` marks a name to be used as written, with no platform prefix.
    if let Some(verbatim) = name.strip_prefix('\u{1}') {
        verbatim.to_owned()
    } else if platform.underscore() {
        format!("_{name}")
    } else {
        name.to_owned()
    }
}

/// Every global variable `module` defines, laid out.
pub fn globals(
    module: &Module,
    layout: &DataLayout,
    platform: Platform,
) -> Result<Vec<Placed>, String> {
    let symbol_of = |name: &str| symbol_name(platform, name);
    let mut out = Vec::new();
    let block_symbol = |function: llrm_mir::context::GlobalId, block: llrm_mir::module::BlockId| {
        let prefix = if platform == Platform::Linux { ".L" } else { "l" };
        crate::dag::globals::block_symbol(prefix, function.0, block.0)
    };
    for variable in llrm_mir::image::variables_with_blocks(module, layout, &symbol_of, Some(&block_symbol))? {
        out.push(Placed {
            binding: binding_of(variable.linkage),
            name: symbol_name(platform, &variable.name),
            bytes: variable.bytes,
            relocs: variable.relocs,
            align: variable.align,
            constant: variable.constant,
            zero: variable.zero,
            loader_section: variable.loader_section,
        });
    }
    Ok(out)
}
