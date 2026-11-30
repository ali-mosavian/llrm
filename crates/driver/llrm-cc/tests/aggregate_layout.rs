//! A struct of three chars is three bytes, aligned as a char, under every
//! row's layout, as clang and gcc lay it out: m68k's `a:0:16` was read as an
//! ABI alignment of 2 and made it 4 (QuickrBasic on m68k printed nothing).

#[test]
fn a_struct_of_bytes_is_as_big_as_its_bytes_on_every_target() {
    let table = llrm_cc::targets(include_str!("../targets.toml")).unwrap();
    let mut module = llrm_mir::parse::module("@g = global { i8, i8, i8 } zeroinitializer\n").unwrap();
    let types = &module.context.types;
    let llrm_mir::module::GlobalKind::Variable(variable) = &module.globals[0].kind else { unreachable!("a variable") };
    for (name, row) in &table {
        for text in std::iter::once(&row.datalayout).chain(&row.clang_datalayout) {
            let layout = llrm_mir::datalayout::DataLayout::parse(text).unwrap();
            assert_eq!(
                (layout.alloc_size(types, variable.ty), layout.align(types, variable.ty)),
                (3, 1),
                "{name}: {text}"
            );
        }
    }
    module.globals.clear();
}
