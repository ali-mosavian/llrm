//! `stream_newline` of QB `console.c`: three paths each take the address of
//! `@pending`, `@used` and `@column`. `MachineCSE`'s PRE hoists the three leas
//! into the entry. The first hoisted value took the number of a register the
//! function owned but the body no longer read (`next_value` was one past the
//! largest value named), so `from_ssa` kept the old def: the readers read a
//! value nothing defined and `liverangecalc` panicked ("a unique value"),
//! refusing `console.c` at 68000 -O2 and -O3.

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = r#"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
@used = external global i32, align 4
@pending = external global [64 x i8], align 1
@column = external global i8, align 1
define void @stream_newline() {
  %1 = load i32, ptr @used, align 4
  %2 = icmp eq i32 %1, 64
  br i1 %2, label %3, label %5
3:
  %4 = tail call i32 @write_file(i32 1, ptr nonnull @pending, i32 64)
  store i8 13, ptr @pending, align 1
  br label %11
5:
  %6 = add nuw nsw i32 %1, 1
  store i32 %6, ptr @used, align 4
  %7 = getelementptr inbounds nuw i8, ptr @pending, i32 %1
  store i8 13, ptr %7, align 1
  store i8 0, ptr @column, align 1
  %8 = icmp eq i32 %6, 64
  br i1 %8, label %9, label %11
9:
  %10 = tail call i32 @write_file(i32 1, ptr nonnull @pending, i32 64)
  br label %11
11:
  %12 = phi i32 [ 0, %9 ], [ %6, %5 ], [ 1, %3 ]
  %13 = add nuw nsw i32 %12, 1
  store i32 %13, ptr @used, align 4
  %14 = getelementptr inbounds nuw i8, ptr @pending, i32 %12
  store i8 10, ptr %14, align 1
  store i8 0, ptr @column, align 1
  %15 = tail call i32 @write_file(i32 1, ptr nonnull @pending, i32 %13)
  store i32 0, ptr @used, align 4
  ret void
}
declare i32 @write_file(i32, ptr, i32)
"#;

#[test]
fn symbol_leas_in_three_paths_compile() {
    for cpu in ["68000", "68020"] {
        for level in [Level::O1, Level::O2, Level::O3] {
            let out = assembly(IR, cpu_of(cpu).unwrap(), level).unwrap_or_else(|why| panic!("{cpu}: {why}"));
            assert!(out.contains("pending"), "{cpu}:\n{out}");
        }
    }
}
