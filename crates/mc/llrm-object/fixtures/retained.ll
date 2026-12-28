; Nothing refers to the `kept_` definitions; `llvm.used` names them, as `__attribute__((retain))` does.
@plain = dso_local global i32 1, align 4
@kept_words = dso_local constant [4 x i32] [i32 5, i32 6, i32 7, i32 8], align 4
@kept_state = dso_local global i32 2, align 4
@kept_zeros = dso_local global [4 x i32] zeroinitializer, align 4
@after = dso_local global i32 3, align 4
@llvm.used = appending global [4 x ptr] [ptr @kept_words, ptr @kept_state, ptr @kept_zeros, ptr @kept_code], section "llvm.metadata"
define dso_local i32 @main() {
  ret i32 0
}
define dso_local i32 @kept_code(i32 %x) {
  %y = add i32 %x, 1
  ret i32 %y
}
define dso_local i32 @other(i32 %x) {
  %y = add i32 %x, 2
  ret i32 %y
}
