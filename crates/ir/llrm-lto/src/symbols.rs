//! What a unit's module says of its symbols: the pin's `irsymtab`
//! ([IRSymtab.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Object/IRSymtab.cpp)).

use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::{self, GlobalKind, GlobalValue, Linkage, Module, UnnamedAddr};
use llrm_object::Visibility;
use llrm_object::symbols::{State, Symbol};

/// The symbols of `module` that other files may see.
pub fn symbols(module: &Module) -> Result<Vec<Symbol>, String> {
    let layout = module.datalayout.as_deref().map(DataLayout::parse).transpose()?.unwrap_or_default();
    let globals = module
        .globals
        .iter()
        .filter_map(
            |global| {
                let name = global.name.as_deref()?;
                let state = linked(module, name, global.linkage, || state(module, &layout, global))?;
                Some(Symbol { name: name.to_owned(), state, visibility: visibility(global.visibility) })
            },
        );
    let aliases = module
        .aliases
        .iter()
        .filter_map(
            |alias| {
                let state = linked(module, &alias.name, alias.linkage, || State::Defined { weak: false })?;
                Some(Symbol { name: alias.name.clone(), state, visibility: visibility(alias.visibility) })
            },
        );
    Ok(globals.chain(aliases).collect())
}

/// The state of the symbol `name`, which is `strong`'s unless its linkage or
/// its comdat says otherwise. None: no other file sees it.
fn linked(
    module: &Module,
    name: &str,
    linkage: Linkage,
    strong: impl Fn() -> State,
) -> Option<State> {
    match linkage {
        _ if name.starts_with("llvm.") => None,
        Linkage::Internal | Linkage::Private | Linkage::Appending => None,
        Linkage::AvailableExternally => Some(State::Undefined { weak: false }),
        Linkage::ExternWeak => Some(State::Undefined { weak: true }),
        Linkage::Weak | Linkage::WeakOdr | Linkage::LinkOnce | Linkage::LinkOnceOdr => Some(match strong() {
            State::Undefined { .. } => State::Undefined { weak: false },
            _ => State::Defined { weak: true },
        }),
        // The linker keeps the first comdat of a name.
        Linkage::External | Linkage::Common => Some(match strong() {
            State::Defined { .. } => State::Defined { weak: folded(module, name) },
            other => other,
        }),
    }
}

fn state(
    module: &Module,
    layout: &DataLayout,
    global: &GlobalValue,
) -> State {
    match &global.kind {
        GlobalKind::Variable(variable) if global.linkage == Linkage::Common => State::Common {
            size: layout.alloc_size(&module.context.types, variable.ty),
            align: variable.align.unwrap_or(1),
        },
        GlobalKind::Variable(variable) if variable.initializer.is_none() => State::Undefined { weak: false },
        GlobalKind::Function(function) if function.is_declaration() => State::Undefined { weak: false },
        _ => State::Defined { weak: false },
    }
}

/// Whether `name` is in a comdat that several files may define.
fn folded(
    module: &Module,
    name: &str,
) -> bool {
    let comdat = module.comdat_of.get(name).and_then(|comdat| module.comdats.get(comdat));
    comdat.is_some_and(|kind| kind != "nodeduplicate")
}

fn visibility(stated: module::Visibility) -> Visibility {
    match stated {
        module::Visibility::Default => Visibility::Default,
        module::Visibility::Hidden => Visibility::Hidden,
        module::Visibility::Protected => Visibility::Protected,
    }
}

/// Whether every file that wants the definition `global` has its own, so that
/// no dynamic table need show it (`GlobalValue::canBeOmittedFromSymbolTable`).
pub fn omissible(global: &GlobalValue) -> bool {
    let constant = match &global.kind {
        GlobalKind::Variable(variable) => variable.constant,
        GlobalKind::Function(_) => true,
    };
    global.linkage == Linkage::LinkOnceOdr
        && match global.unnamed_addr {
            UnnamedAddr::Global => true,
            UnnamedAddr::Local => constant,
            UnnamedAddr::None => false,
        }
}

#[cfg(test)]
#[path = "symbols_tests.rs"]
mod tests;
