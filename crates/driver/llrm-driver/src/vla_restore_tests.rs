//! A saved stack pointer that the register allocator spills or splits is
//! saved once and restored, not read again where it is wanted.

use llrm_codegen::driver::flags::Flags;

fn flags(arguments: &[&str]) -> Flags {
    let argv: Vec<String> = arguments.iter().map(|one| one.to_string()).collect();
    let mut flags = Flags::default();
    let mut at = 0;
    while at < argv.len() {
        assert!(flags.take(&argv, &mut at).unwrap());
        at += 1;
    }
    flags
}

/// vla_loop_stack_restored -O1 (the unrolled shape of its nested loop): the
/// saved `sp` lives across two calls, so it was spilled; the spiller took
/// `mov v, sp` for a definition it could make again (it reads no virtual
/// register) and made it again at the restore, after the alloca had moved `sp`.
/// The restore freed nothing and each trip's array sat lower (reports
/// `1000010000034000132` where gcc, clang and the pin print `93`).
#[test]
fn a_saved_stack_pointer_that_is_spilled_is_restored_from_its_save() {
    let text = include_str!("tests_data/vla_loop_split_stack_save.ll");
    let (built, _) = crate::llc::compiled(&flags(&["-m64", "-O1"]), text, "nested").unwrap();
    let listing = llrm_codegen::backend::masm::text(&built).unwrap();
    let nested: Vec<&str> = listing
        .lines()
        .skip_while(|line| *line != "nested proc near")
        .take_while(|line| *line != "nested endp")
        .collect();
    let writes = nested.iter().filter(|line| line.trim().starts_with("mov rsp,")).count();
    assert!(writes >= 2, "the alloca writes rsp and the restore must too ({writes} writes): {listing}");
}
