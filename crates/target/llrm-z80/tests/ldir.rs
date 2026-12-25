//! A byte-copy loop is an `ldir` where that is cheaper (DEVIATE
//! Z80-LDIR-LOOP). Without it `lz4` -O2 was 283 B and 37,979 T for 272 and
//! 18,361.

use std::process::Command;

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

const DATALAYOUT: &str = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8";

/// `%n` bytes copied from `%s` to `%d` one at a time, a count of zero taking
/// the loop once round; returns the destination's end. `load` and `store` are
/// the accesses' keywords.
fn copy_loop(
    load: &str,
    store: &str,
) -> String {
    format!(
        "target datalayout = \"{DATALAYOUT}\"\n\
         define ptr @cp(ptr %d, ptr %s, i16 %n) {{\nentry:\n  br label %loop\nloop:\n  \
         %p = phi ptr [ %s, %entry ], [ %p1, %loop ]\n  %q = phi ptr [ %d, %entry ], [ %q1, %loop ]\n  \
         %k = phi i16 [ %n, %entry ], [ %k1, %loop ]\n  %b = {load} i8, ptr %p\n  {store} i8 %b, ptr %q\n  \
         %p1 = getelementptr i8, ptr %p, i16 1\n  %q1 = getelementptr i8, ptr %q, i16 1\n  \
         %k1 = add i16 %k, -1\n  %done = icmp eq i16 %k1, 0\n  br i1 %done, label %out, label %loop\nout:\n  ret ptr %q1\n}}\n"
    )
}

/// [`copy_loop`] counting by the low byte of `%n`, then by `%n`: the first loop
/// alone is smaller than its `ldir`, the two together are not.
fn byte_count_then_word_count() -> String {
    format!(
        "target datalayout = \"{DATALAYOUT}\"\n\
         define ptr @cp(ptr %d, ptr %s, i16 %n) {{\nentry:\n  %low = trunc i16 %n to i8\n  br label %one\none:\n  \
         %p = phi ptr [ %s, %entry ], [ %p1, %one ]\n  %q = phi ptr [ %d, %entry ], [ %q1, %one ]\n  \
         %k = phi i8 [ %low, %entry ], [ %k1, %one ]\n  %b = load i8, ptr %p\n  store i8 %b, ptr %q\n  \
         %p1 = getelementptr i8, ptr %p, i16 1\n  %q1 = getelementptr i8, ptr %q, i16 1\n  \
         %k1 = add i8 %k, -1\n  %done = icmp eq i8 %k1, 0\n  br i1 %done, label %two, label %one\ntwo:\n  \
         %r = phi ptr [ %p1, %one ], [ %r1, %two ]\n  %t = phi ptr [ %q1, %one ], [ %t1, %two ]\n  \
         %j = phi i16 [ %n, %one ], [ %j1, %two ]\n  %c = load i8, ptr %r\n  store i8 %c, ptr %t\n  \
         %r1 = getelementptr i8, ptr %r, i16 1\n  %t1 = getelementptr i8, ptr %t, i16 1\n  \
         %j1 = add i16 %j, -1\n  %end = icmp eq i16 %j1, 0\n  br i1 %end, label %out, label %two\nout:\n  ret ptr %t1\n}}\n"
    )
}

/// [`copy_loop`] reading at a fixed offset from where it writes, as LSR has an
/// LZ77 match copy.
fn copy_loop_at_offset() -> String {
    format!(
        "target datalayout = \"{DATALAYOUT}\"\n\
         define ptr @cp(ptr %d, ptr %s, i16 %n) {{\nentry:\n  %si = ptrtoint ptr %s to i16\n  \
         %di = ptrtoint ptr %d to i16\n  %off = sub i16 %si, %di\n  br label %loop\nloop:\n  \
         %q = phi ptr [ %d, %entry ], [ %q1, %loop ]\n  %k = phi i16 [ %n, %entry ], [ %k1, %loop ]\n  \
         %p = getelementptr i8, ptr %q, i16 %off\n  %b = load i8, ptr %p\n  store i8 %b, ptr %q\n  \
         %q1 = getelementptr i8, ptr %q, i16 1\n  %k1 = add i16 %k, -1\n  \
         %done = icmp eq i16 %k1, 0\n  br i1 %done, label %out, label %loop\nout:\n  ret ptr %q1\n}}\n"
    )
}

fn have(tool: &str) -> bool {
    Command::new("which").arg(tool).output().is_ok_and(|o| o.status.success())
}

/// Bytes 1..=5 at 0x9000 copied by `cp(dst, 0x9000, n)`: the five bytes at
/// 0x9000 afterwards, and the pointer `cp` returns.
fn run(
    ir: &str,
    dst: u16,
    n: u16,
) -> (Vec<u8>, u16) {
    let guard = tempfile::tempdir().unwrap();
    let dir = guard.path().to_path_buf();
    let body = text(ir, "cp", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let fill: String = (1..=5).map(|i| format!("\tld a,#{i}\n\tld (0x{:x}),a\n", 0x9000 + i - 1)).collect();
    let asm = format!(
        "\t.area _HEADER (ABS)\n\t.org 0\n\tld sp,#0\n{fill}\tld hl,#{dst}\n\tld de,#0x9000\n\tld bc,#{n}\n\tcall _cp\n\
         \tld (0xa000),de\n\thalt\n\t.area _CODE\n\t.globl _cp\n{body}"
    );
    std::fs::write(dir.join("t.s"), asm).expect("writes");
    let sh = |cmd: &[&str]| {
        let out = Command::new(cmd[0]).args(&cmd[1..]).current_dir(&dir).output().expect("runs");
        assert!(
            out.status.success(),
            "{cmd:?}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    };
    sh(&["sdasz80", "-o", "t.rel", "t.s"]);
    sh(&["sdldz80", "-i", "-b", "_CODE=0x100", "t.ihx", "t.rel"]);
    std::fs::write(dir.join("cmds"), "run\ndump rom 0x9000 0x9004\ndump rom 0xa000 0xa001\nquit\n").expect("writes");
    let out = Command::new("sh")
        .args(["-c", "ucsim_z80 -t Z80 -q -w t.ihx -c - < cmds"])
        .current_dir(&dir)
        .output()
        .expect("runs");
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    let bytes = |start: &str, count: usize| -> Vec<u8> {
        let line =
            out.lines().find(|line| line.starts_with(start)).unwrap_or_else(|| panic!("no dump of {start}:\n{out}"));
        line.split_whitespace().skip(1).take(count).map(|byte| u8::from_str_radix(byte, 16).expect("hex")).collect()
    };
    let end = bytes("0xa000", 2);
    (bytes("0x9000", 5), u16::from(end[0]) | u16::from(end[1]) << 8)
}

/// Whether the sdcc tools are here; without them the test fails unless
/// `Z80_ORACLE_OPTIONAL` is 1.
fn can_run() -> bool {
    let found = ["sdasz80", "sdldz80", "ucsim_z80"].into_iter().all(have);
    assert!(found || std::env::var("Z80_ORACLE_OPTIONAL").is_ok_and(|flag| flag == "1"), "sdcc tools not found");
    found
}

/// The loop was kept at every level: 11 B and 42 T a byte for 4 B and 21 T.
/// With the source an offset from the destination, as in lz4's match copy, it
/// was 49 B for 21.
#[test]
fn a_byte_copy_loop_is_an_ldir() {
    for ir in [copy_loop("load", "store"), copy_loop_at_offset()] {
        for level in [Level::O1, Level::O2, Level::O3, Level::Os, Level::Oz] {
            let body = text(&ir, "cp", 0, &Request::new(level)).expect("compiles");
            assert!(body.contains("ldir") && !body.contains("jr nz"), "{level:?}:\n{body}");
        }
    }
}

/// `for (i = 0; i < 40; i++) d[i] = s[i]` counts in a byte; its `ldir` loads
/// the word, 3 B, where stepping the byte into one took 7.
#[test]
fn a_constant_byte_count_is_loaded_as_a_word() {
    let ir = copy_loop("load", "store").replace("[ %n, %entry ]", "[ 40, %entry ]");
    let body = text(&ir, "cp", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(body.contains("ld bc, #40") && body.contains("ldir"), "{body}");
}

/// Each access of a volatile copy happens once and in order, which `ldir` does
/// not promise.
#[test]
fn a_volatile_copy_stays_a_loop() {
    for (load, store) in [("load volatile", "store"), ("load", "store volatile")] {
        let body = text(&copy_loop(load, store), "cp", 0, &Request::new(Level::O2)).expect("compiles");
        assert!(!body.contains("ldir") && body.contains("jr nz"), "{load}, {store}:\n{body}");
    }
}

/// A byte count tested on the way in is widened as it is, with no `dec` and
/// `inc` for the count of zero: mcopy, 23 B and 494 T as a loop.
#[test]
fn a_guarded_byte_count_needs_no_step_for_zero() {
    let body = text(include_str!("kernels/ir/mcopy.ll"), "mcopy", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(body.contains("ldir") && !body.contains("inc bc"), "{body}");
}

/// A destination one above the source repeats the first byte down the buffer,
/// as the byte loop does and `memmove` would not; the pointer returned is the
/// destination's end.
#[test]
fn an_overlapping_copy_repeats_and_the_end_pointer_is_the_destinations() {
    if !can_run() {
        return;
    }
    for ir in [copy_loop("load", "store"), copy_loop_at_offset()] {
        assert_eq!(run(&ir, 0x9001, 4), (vec![1, 1, 1, 1, 1], 0x9005));
        assert_eq!(run(&ir, 0x9000, 1), (vec![1, 2, 3, 4, 5], 0x9001));
    }
}

/// A byte count of zero is 256 trips, not `ldir`'s 65536.
#[test]
fn a_byte_count_of_zero_copies_256_bytes() {
    if !can_run() {
        return;
    }
    let ir = byte_count_then_word_count();
    let body = text(&ir, "cp", 0, &Request::new(Level::O2)).expect("compiles");
    assert_eq!(body.matches("ldir").count(), 2, "{body}");
    for count in [1, 255, 256] {
        assert_eq!(run(&ir, 0x9100, count).1, 0x9100 + 2 * count, "{count}");
    }
}
