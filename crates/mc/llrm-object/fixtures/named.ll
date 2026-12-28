; Definitions in the sections the program names. `first` and `second` are parts of a table of 3-byte entries.
@first = dso_local global [3 x i8] c"abc", section "mysec", align 1
@second = dso_local global [3 x i8] c"def", section "mysec", align 1
@zeros = dso_local global [3 x i8] zeroinitializer, section "mysec", align 1
@words = dso_local constant [4 x i32] [i32 5, i32 6, i32 7, i32 8], section "myro", align 4
@cleared = dso_local global [4 x i32] zeroinitializer, section ".bss.mine", align 4
define dso_local i32 @code(i32 %x) section "mytext" {
  %y = add i32 %x, 1
  ret i32 %y
}
define dso_local i32 @more(i32 %x) section "mytext" {
  %y = add i32 %x, 2
  ret i32 %y
}
