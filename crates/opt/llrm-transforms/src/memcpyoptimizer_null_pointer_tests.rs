//! `isBytewiseValue` of a null pointer: the zero byte, at the pointer's store
//! size.

use llrm_analysis::testing::DOS;

use super::MemCpyOptimizer;
use crate::testing::{managed, parsed, results};

fn merged(
    text: &str,
    inputs: &[&[i128]],
) -> String {
    let before = parsed(&format!("{DOS}{text}"));
    let mut module = before.clone();
    let after = managed(&mut module, MemCpyOptimizer);
    assert_eq!(results(&module, inputs), results(&before, inputs), "{after}");
    after
}

/// `value` stored to four adjacent pointer cells of @a (the pin's profit bar
/// for a memset is four stores), then @a read back.
fn pointers(value: &str) -> String {
    let mut body = format!("  store ptr {value}, ptr @a\n");
    for at in 1..4 {
        body += &format!("  %p{at} = getelementptr i8, ptr @a, i16 {}\n  store ptr {value}, ptr %p{at}\n", at * 2);
    }
    format!(
        "@a = global [64 x i8] zeroinitializer\n\ndefine i16 @f(i16 %x) {{\nb0:\n{body}  %r = load i16, ptr @a\n  ret i16 %r\n}}\n"
    )
}

/// Four `store ptr null` stayed four stores (`isBytewiseValue` only saw
/// integers and floats), where the pin writes one memset: a struct of null
/// pointers was 4 `mov qword` (32 B) at m64 -O1 against `xorps` and 2
/// `movups` (11 B), a QB module +80 B; the address of a global is not a fill.
#[test]
fn four_null_pointers_are_one_memset_and_a_global_address_is_not() {
    let after = merged(&pointers("null"), &[&[7]]);
    assert!(after.contains("i8 0, i16 8, i1 false"), "{after}");
    let after = merged(&pointers("@a"), &[&[7]]);
    assert!(!after.contains("llvm.memset"), "{after}");
}
