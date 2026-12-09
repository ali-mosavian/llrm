//! FUNCSPEC-O3-M68K. At -O3 a recursive function called with a constant is
//! cloned for it, as gcc's `fib.constprop` is (the pin's minimum size of 500
//! keeps every small function out). Without it `fib(20)` stayed one call of
//! the recursion: bench `fib` -O3 68020 ran 969,939 clocks, 23% over gcc's
//! 786,645; with it 54,951. Corpus -O3: 16 programs change, none slower.

use llrm_m68k::driver::{Level, assembly, cpu_of};

const FIB: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
define internal i32 @fib(i32 %n) {
entry:
  %small = icmp slt i32 %n, 2
  br i1 %small, label %base, label %rec
base:
  ret i32 %n
rec:
  %a = sub i32 %n, 1
  %b = sub i32 %n, 2
  %x = call i32 @fib(i32 %a)
  %y = call i32 @fib(i32 %b)
  %s = add i32 %x, %y
  ret i32 %s
}
define i32 @k() {
  %r = call i32 @fib(i32 20)
  ret i32 %r
}
";

#[test]
fn a_recursive_call_with_a_constant_is_cloned_at_o3() {
    let out = assembly(FIB, cpu_of("68020").unwrap(), Level::O3).expect("compiles");
    assert!(!out.contains("pea\t20:w"), "k still calls fib(20):\n{out}");
}

#[test]
fn a_recursive_call_with_a_constant_is_kept_at_o2() {
    let out = assembly(FIB, cpu_of("68020").unwrap(), Level::O2).expect("compiles");
    assert!(out.contains("pea\t20:w"), "the pin's -O2 specializes it:\n{out}");
}
