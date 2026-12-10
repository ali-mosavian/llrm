use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::InstId;
use llrm_mir::opcode::{BinaryOp, Opcode};

use crate::combine::{Combiner, Visit, combine_with};
use crate::combine_addsub::visit_add;
use crate::testing::{parsed, printed};

/// `visitAdd` alone, through the driver.
fn visit(
    c: &mut Combiner,
    inst: InstId,
) -> Visit {
    if c.function.instruction(inst).opcode == Opcode::Binary(BinaryOp::Add) { visit_add(c, inst) } else { Visit::None }
}

fn combined(
    params: &str,
    body: &str,
) -> String {
    let text = format!("define i32 @f({params}) {{\nb0:\n{body}}}\n");
    let mut module = parsed(&text);
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with(context, &globals, &metadata, &DataLayout::default(), function, visit);
    printed(&module)
}

const PAIR: &str = "i32 %a, i32 %b, i32 %m";

/// Eight terms of one pair, signed and unsigned (the C of `word_compares`):
/// the sum stayed eight selects and adds in the pin and in ours, ~48
/// instructions an iteration on the 68020 against gcc's ~26.
#[test]
fn eight_orders_of_one_pair_are_two_compares_per_signedness() {
    let out = combined(
        PAIR,
        "  %lt = icmp ult i32 %a, %b\n  %gt = icmp ugt i32 %a, %b\n  %slt = icmp slt i32 %a, %b\n  %sgt = icmp sgt i32 %a, %b\n\
         %t1 = zext i1 %lt to i32\n  %t2 = select i1 %gt, i32 0, i32 2\n  %t3 = select i1 %gt, i32 4, i32 0\n  %t4 = select i1 %lt, i32 0, i32 8\n\
         %t5 = select i1 %slt, i32 16, i32 0\n  %t6 = select i1 %sgt, i32 0, i32 32\n  %t7 = select i1 %sgt, i32 64, i32 0\n  %t8 = select i1 %slt, i32 0, i32 128\n\
         %s1 = add i32 %m, %t1\n  %s2 = add i32 %s1, %t2\n  %s3 = add i32 %s2, %t3\n  %s4 = add i32 %s3, %t4\n  %s5 = add i32 %s4, %t5\n  %s6 = add i32 %s5, %t6\n  %s7 = add i32 %s6, %t7\n  %s8 = add i32 %s7, %t8\n  ret i32 %s8\n",
    );
    assert_eq!(out.matches("select").count(), 4, "{out}");
    assert_eq!(out.matches("icmp").count(), 4, "{out}");
    for constant in ["i32 3,", "i32 10", "i32 12", "i32 48", "i32 160", "i32 192"] {
        assert!(out.contains(constant), "missing {constant}:\n{out}");
    }
    assert_eq!(out.matches("add i32").count(), 2, "{out}");
}

/// The same pair read swapped (`b > a` is `a < b`) joins the group.
#[test]
fn a_swapped_compare_joins_its_pair() {
    let out = combined(
        PAIR,
        "  %p = icmp ult i32 %a, %b\n  %q = icmp ugt i32 %b, %a\n  %t1 = select i1 %p, i32 1, i32 0\n  %t2 = select i1 %q, i32 0, i32 6\n\
         %s1 = add i32 %m, %t1\n  %s2 = add i32 %s1, %t2\n  ret i32 %s2\n",
    );
    assert_eq!(out.matches("select").count(), 1, "{out}");
}

/// Two selects of one condition that is no compare make one select.
#[test]
fn selects_of_one_condition_are_one_select() {
    let out = combined(
        "i1 %c, i32 %m, i32 %n",
        "  %t1 = select i1 %c, i32 1, i32 0\n  %x = add i32 %m, %t1\n  %t2 = zext i1 %c to i32\n  %y = add i32 %x, %n\n  %t3 = select i1 %c, i32 5, i32 9\n  %z = add i32 %y, %t3\n  %r = add i32 %z, %t2\n  ret i32 %r\n",
    );
    assert_eq!(out.matches("select").count(), 1, "{out}");
}

/// Compares of different pairs stay apart.
#[test]
fn compares_of_different_pairs_are_not_merged() {
    let out = combined(
        PAIR,
        "  %p = icmp ult i32 %a, %b\n  %q = icmp ugt i32 %a, %m\n  %t1 = select i1 %p, i32 1, i32 0\n  %t2 = select i1 %q, i32 4, i32 0\n\
         %s1 = add i32 %m, %t1\n  %s2 = add i32 %s1, %t2\n  ret i32 %s2\n",
    );
    assert_eq!(out.matches("select").count(), 2, "{out}");
}

/// A select that something else reads stays: merging it would not remove it.
#[test]
fn a_select_with_another_user_is_left() {
    let out = combined(
        "i1 %c, i32 %m",
        "  %t1 = select i1 %c, i32 1, i32 0\n  %t2 = select i1 %c, i32 5, i32 9\n  %x = add i32 %m, %t1\n  %y = add i32 %x, %t2\n  %z = add i32 %y, %t1\n  ret i32 %z\n",
    );
    assert!(out.matches("select").count() >= 2, "{out}");
}
