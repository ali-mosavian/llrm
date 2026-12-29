use llrm_mir::{parse, print};

use super::{Refusal, Unit};

const TEXT: &str = "define i32 @one() {\n  ret i32 1\n}\n";

fn unit() -> Unit {
    Unit {
        triple: Some("x86_64-unknown-linux-gnu".to_owned()),
        options: vec!["-O2".to_owned(), "-fno-inline=two\nlines".to_owned()],
        module: parse::module(TEXT).expect("parses"),
    }
}

fn refusal(bytes: &[u8]) -> Refusal {
    Unit::read(bytes, "a").err().expect("refused")
}

#[test]
fn a_unit_reads_back_as_it_was_written() {
    let read = Unit::read(&unit().write("a"), "a").unwrap_or_else(|why| panic!("{why}"));
    assert_eq!((read.triple, read.options), (unit().triple, unit().options));
    assert_eq!(print::module(&read.module), TEXT);
}

#[test]
fn another_builds_unit_is_told_from_a_damaged_one() {
    assert_eq!(refusal(&unit().write("b")), Refusal::OtherBuild("b".to_owned()));
    assert_eq!(refusal(b"\x7fELF"), Refusal::NotAUnit);
    let whole = unit().write("a");
    for end in 0..whole.len() {
        assert!(matches!(refusal(&whole[..end]), Refusal::NotAUnit | Refusal::Damaged(_)), "cut at {end}");
    }
}
