//! A module's global variables as assembly: the section each goes in, its
//! label, its bytes and the pointers in them. The bytes and pointers are
//! `llrm_mir::image`'s, shared with the other targets.

use std::fmt::Write;

use llrm_mir::Module;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::image::{Export, Variable, variables_with_blocks};
use llrm_object::own::{Place, Places};
use llrm_object::{Role, Title};

/// The variables `module` defines, as assembly text. Empty if it defines none.
pub fn assembly(
    module: &Module,
    layout: &DataLayout,
    places: &Places,
) -> Result<String, String> {
    let symbol_of = |name: &str| symbol(name);
    let mut out = String::new();
    for variable in with_constructors(variables_with_blocks(
        module,
        layout,
        &symbol_of,
        Some(&llrm_codegen::backend::blockaddress::symbol),
    )?)? {
        object(&mut out, &variable, places);
    }
    Ok(out)
}

/// `llvm.global_ctors` as the nameless table of init-function pointers the
/// loader calls before `main` (`.init_array`); destructors are refused.
pub fn with_constructors(variables: Vec<Variable>) -> Result<Vec<Variable>, String> {
    variables
        .into_iter()
        .map(|variable| match variable.name.as_str() {
            "llvm.global_ctors" => Ok(llrm_mir::image::constructor_table(&variable, 4, true)),
            "llvm.global_dtors" => Err("llvm.global_dtors: destructors are not supported".to_owned()),
            _ => Ok(variable),
        })
        .collect()
}

/// `\01` marks a name to be used as written.
pub(crate) fn symbol(name: &str) -> String {
    name.strip_prefix('\u{1}').unwrap_or(name).to_owned()
}

/// The role of `variable` and the section it goes to. The nameless table of
/// init-function pointers has its own.
pub(crate) fn home<'a>(
    variable: &Variable,
    places: &'a Places,
) -> (Role, Place<'a>) {
    let (role, base) = if variable.name.is_empty() {
        return (Role::InitFunctions, Place { name: ".init_array", title: Title::Role, retain: false });
    } else if variable.uninitialized() {
        (Role::Bss, ".bss")
    } else if variable.constant {
        (Role::ROData, ".rodata")
    } else {
        (Role::Data, ".data")
    };
    let place = places.data(&symbol(&variable.name), base);
    let named = || llrm_object::named::role(place.name, variable.constant, variable.zero);
    (if place.title == Title::Program { named() } else { role }, place)
}

/// The operands of the `.section` that switches to `place`.
pub(crate) fn section(
    role: Role,
    place: &Place,
) -> String {
    let flags = match role {
        Role::Text => "ax",
        Role::ROData => "a",
        _ => "aw",
    };
    let retain = if place.retain { "R" } else { "" };
    let kind = if role == Role::Bss { ",@nobits" } else { "" };
    match &place.title {
        Title::Role if role == Role::InitFunctions => format!("{},\"aw\"", place.name),
        Title::Role => place.name.to_owned(),
        Title::Definition(one) => format!("{}.{one},\"{flags}{retain}\"{kind}", place.name),
        Title::Program => format!("{},\"{flags}{retain}\"{kind}", place.name),
    }
}

fn object(
    out: &mut String,
    variable: &Variable,
    places: &Places,
) {
    let name = symbol(&variable.name);
    let (role, place) = home(variable, places);
    let _ = writeln!(out, "\t.section\t{}", section(role, &place));
    let _ = writeln!(out, "\t.balign\t{}", variable.align);
    match variable.export {
        Export::Public => {
            let _ = writeln!(out, "\t.globl\t{name}");
        }
        Export::Weak => {
            let _ = writeln!(out, "\t.weak\t{name}");
        }
        Export::Local => {}
    }
    if !name.is_empty() {
        let _ = writeln!(out, "{name}:");
    }
    if role == Role::Bss {
        let _ = writeln!(out, "\t.skip\t{}", variable.bytes.len().max(1));
        return;
    }
    let mut relocs: Vec<_> = variable.relocs.iter().collect();
    relocs.sort_by_key(|reloc| reloc.at);
    let mut at = 0;
    for reloc in relocs {
        bytes(out, &variable.bytes[at..reloc.at]);
        match reloc.addend {
            0 => {
                let _ = writeln!(out, "\t.long\t{}", reloc.symbol);
            }
            addend => {
                let _ = writeln!(out, "\t.long\t{}{addend:+}", reloc.symbol);
            }
        }
        at = reloc.at + 4;
    }
    bytes(out, &variable.bytes[at..]);
}

/// `.byte` lines, sixteen to a line; a run of zeros longer than that is a
/// `.skip`.
fn bytes(
    out: &mut String,
    mut rest: &[u8],
) {
    while !rest.is_empty() {
        let zeros = rest.iter().take_while(|&&byte| byte == 0).count();
        if zeros >= 16 {
            let _ = writeln!(out, "\t.skip\t{zeros}");
            rest = &rest[zeros..];
            continue;
        }
        let line = rest.len().min(16);
        let text: Vec<String> = rest[..line].iter().map(u8::to_string).collect();
        let _ = writeln!(out, "\t.byte\t{}", text.join(", "));
        rest = &rest[line..];
    }
}
