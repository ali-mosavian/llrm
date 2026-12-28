use llrm_mir::context::GlobalId;
use llrm_mir::module::Module;
use llrm_mir::passes::PassManager;
use llrm_mir::program::Program;

use super::globaldce::GlobalDce;
use crate::testing::{parsed, printed};

const DEAD: &str = "@table = internal global [2 x i16] [i16 1, i16 2]
@unused = internal global i16 7
@kept = internal global i16 9
declare i16 @outside()

define internal i16 @helper() {
b:
  %v = load i16, ptr @table
  ret i16 %v
}

define internal i16 @orphan() {
b:
  %v = load i16, ptr @unused
  %w = call i16 @outside()
  ret i16 %v
}

define internal i16 @entered() {
b:
  ret i16 3
}

define i16 @f() {
b:
  %v = call i16 @helper()
  ret i16 %v
}
";

fn swept(text: &str) -> String {
    printed(&swept_by(text, &[GlobalDce::Remove]))
}

fn swept_by(
    text: &str,
    sweeps: &[GlobalDce],
) -> Module {
    let mut program = Program::new(vec![parsed(text)], std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    program.exports.entries = ["entered".to_owned()].into();
    program.exports.kept = ["kept".to_owned()].into();
    let mut manager = PassManager::default();
    manager.verify_each = true;
    for &one in sweeps {
        manager.add_program(one);
    }
    manager.run(&mut program).unwrap();
    program.modules.remove(0)
}

/// An internal body and variable nothing live names went on to isel and
/// into the object.
#[test]
fn test_what_nothing_live_names_is_deleted() {
    let text = swept(DEAD);
    assert!(!text.contains("@orphan") && !text.contains("@unused"), "{text}");
    assert!(text.contains("define internal i16 @helper()") && text.contains("load i16, ptr @table"), "{text}");
}

/// Deleting renumbers the rest; an entry, a kept variable and a
/// declaration stay whether or not anything names them.
#[test]
fn test_roots_and_declarations_stay() {
    let text = swept(DEAD);
    for one in ["@entered", "@kept", "declare i16 @outside()", "call i16 @helper()"] {
        assert!(text.contains(one), "{one}\n{text}");
    }
}

/// Before: sweeping dead globals renumbered the functions that stay, and the
/// address of a block still named its function by the old number: every
/// `blockaddress` printed as `inttoptr 1` and lowered to a jump nowhere (QB's
/// `exec.c`, whose label table sits after dead globals).
#[test]
fn a_block_address_follows_its_function_through_the_sweep() {
    let text = swept(
        "@gone = internal global i16 7
@t = internal constant [1 x ptr] [ptr blockaddress(@f, %e)]

define i16 @f(ptr %p) {
b:
  %q = load ptr, ptr @t
  indirectbr ptr %q, [label %e]

e:
  ret i16 3
}
",
    );
    assert!(text.contains("blockaddress(@f, %e)") && !text.contains("inttoptr"), "{text}");
}

/// The sweep before the late function passes renumbered what stays, and no
/// build of a trial could take a run from one that had swept other globals:
/// 1,400 pipelines of an x86-32 -Os compile of one C module were run again.
#[test]
fn an_emptied_global_leaves_the_others_their_ids() {
    let before = parsed(DEAD);
    let after = swept_by(DEAD, &[GlobalDce::Empty]);
    assert_eq!(after.globals.len(), before.globals.len());
    let mut emptied = 0;
    for (at, was) in before.globals.iter().enumerate() {
        let now = after.global(GlobalId(at as u32));
        emptied += usize::from(now.name.is_none());
        assert!(now.name.is_none() || now.name == was.name, "{:?} is where {:?} was", now.name, was.name);
    }
    assert_eq!(emptied, 2, "@unused and @orphan");
}

/// An emptied global is external, as LLVM's `deleteBody` leaves it, and was
/// taken for an exported one: it stayed, and the assembler was given a symbol
/// with no name.
#[test]
fn an_emptied_global_is_removed_by_the_next_sweep() {
    let text = printed(&swept_by(DEAD, &[GlobalDce::Empty, GlobalDce::Remove]));
    assert_eq!(text, swept(DEAD));
}
