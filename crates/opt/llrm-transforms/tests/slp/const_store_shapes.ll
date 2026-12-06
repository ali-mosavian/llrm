target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"

define void @f_i8_2_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 7, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 7, ptr %g1, align 1
  ret void
}

define void @f_i8_2_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 3, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 4, ptr %g1, align 1
  ret void
}

define void @f_i8_3_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 7, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 7, ptr %g1, align 1
  %g2 = getelementptr inbounds i8, ptr %p, i64 2
  store i8 7, ptr %g2, align 1
  ret void
}

define void @f_i8_3_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 3, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 4, ptr %g1, align 1
  %g2 = getelementptr inbounds i8, ptr %p, i64 2
  store i8 5, ptr %g2, align 1
  ret void
}

define void @f_i8_4_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 7, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 7, ptr %g1, align 1
  %g2 = getelementptr inbounds i8, ptr %p, i64 2
  store i8 7, ptr %g2, align 1
  %g3 = getelementptr inbounds i8, ptr %p, i64 3
  store i8 7, ptr %g3, align 1
  ret void
}

define void @f_i8_4_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 3, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 4, ptr %g1, align 1
  %g2 = getelementptr inbounds i8, ptr %p, i64 2
  store i8 5, ptr %g2, align 1
  %g3 = getelementptr inbounds i8, ptr %p, i64 3
  store i8 6, ptr %g3, align 1
  ret void
}

define void @f_i8_8_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 7, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 7, ptr %g1, align 1
  %g2 = getelementptr inbounds i8, ptr %p, i64 2
  store i8 7, ptr %g2, align 1
  %g3 = getelementptr inbounds i8, ptr %p, i64 3
  store i8 7, ptr %g3, align 1
  %g4 = getelementptr inbounds i8, ptr %p, i64 4
  store i8 7, ptr %g4, align 1
  %g5 = getelementptr inbounds i8, ptr %p, i64 5
  store i8 7, ptr %g5, align 1
  %g6 = getelementptr inbounds i8, ptr %p, i64 6
  store i8 7, ptr %g6, align 1
  %g7 = getelementptr inbounds i8, ptr %p, i64 7
  store i8 7, ptr %g7, align 1
  ret void
}

define void @f_i8_8_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i8, ptr %p, i64 0
  store i8 3, ptr %g0, align 1
  %g1 = getelementptr inbounds i8, ptr %p, i64 1
  store i8 4, ptr %g1, align 1
  %g2 = getelementptr inbounds i8, ptr %p, i64 2
  store i8 5, ptr %g2, align 1
  %g3 = getelementptr inbounds i8, ptr %p, i64 3
  store i8 6, ptr %g3, align 1
  %g4 = getelementptr inbounds i8, ptr %p, i64 4
  store i8 7, ptr %g4, align 1
  %g5 = getelementptr inbounds i8, ptr %p, i64 5
  store i8 8, ptr %g5, align 1
  %g6 = getelementptr inbounds i8, ptr %p, i64 6
  store i8 9, ptr %g6, align 1
  %g7 = getelementptr inbounds i8, ptr %p, i64 7
  store i8 10, ptr %g7, align 1
  ret void
}

define void @f_i16_2_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 7, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 7, ptr %g1, align 2
  ret void
}

define void @f_i16_2_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 3, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 4, ptr %g1, align 2
  ret void
}

define void @f_i16_3_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 7, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 7, ptr %g1, align 2
  %g2 = getelementptr inbounds i16, ptr %p, i64 2
  store i16 7, ptr %g2, align 2
  ret void
}

define void @f_i16_3_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 3, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 4, ptr %g1, align 2
  %g2 = getelementptr inbounds i16, ptr %p, i64 2
  store i16 5, ptr %g2, align 2
  ret void
}

define void @f_i16_4_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 7, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 7, ptr %g1, align 2
  %g2 = getelementptr inbounds i16, ptr %p, i64 2
  store i16 7, ptr %g2, align 2
  %g3 = getelementptr inbounds i16, ptr %p, i64 3
  store i16 7, ptr %g3, align 2
  ret void
}

define void @f_i16_4_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 3, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 4, ptr %g1, align 2
  %g2 = getelementptr inbounds i16, ptr %p, i64 2
  store i16 5, ptr %g2, align 2
  %g3 = getelementptr inbounds i16, ptr %p, i64 3
  store i16 6, ptr %g3, align 2
  ret void
}

define void @f_i16_8_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 7, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 7, ptr %g1, align 2
  %g2 = getelementptr inbounds i16, ptr %p, i64 2
  store i16 7, ptr %g2, align 2
  %g3 = getelementptr inbounds i16, ptr %p, i64 3
  store i16 7, ptr %g3, align 2
  %g4 = getelementptr inbounds i16, ptr %p, i64 4
  store i16 7, ptr %g4, align 2
  %g5 = getelementptr inbounds i16, ptr %p, i64 5
  store i16 7, ptr %g5, align 2
  %g6 = getelementptr inbounds i16, ptr %p, i64 6
  store i16 7, ptr %g6, align 2
  %g7 = getelementptr inbounds i16, ptr %p, i64 7
  store i16 7, ptr %g7, align 2
  ret void
}

define void @f_i16_8_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i16, ptr %p, i64 0
  store i16 3, ptr %g0, align 2
  %g1 = getelementptr inbounds i16, ptr %p, i64 1
  store i16 4, ptr %g1, align 2
  %g2 = getelementptr inbounds i16, ptr %p, i64 2
  store i16 5, ptr %g2, align 2
  %g3 = getelementptr inbounds i16, ptr %p, i64 3
  store i16 6, ptr %g3, align 2
  %g4 = getelementptr inbounds i16, ptr %p, i64 4
  store i16 7, ptr %g4, align 2
  %g5 = getelementptr inbounds i16, ptr %p, i64 5
  store i16 8, ptr %g5, align 2
  %g6 = getelementptr inbounds i16, ptr %p, i64 6
  store i16 9, ptr %g6, align 2
  %g7 = getelementptr inbounds i16, ptr %p, i64 7
  store i16 10, ptr %g7, align 2
  ret void
}

define void @f_i32_2_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 7, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 7, ptr %g1, align 4
  ret void
}

define void @f_i32_2_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 3, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 4, ptr %g1, align 4
  ret void
}

define void @f_i32_3_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 7, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 7, ptr %g1, align 4
  %g2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 7, ptr %g2, align 4
  ret void
}

define void @f_i32_3_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 3, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 4, ptr %g1, align 4
  %g2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 5, ptr %g2, align 4
  ret void
}

define void @f_i32_4_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 7, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 7, ptr %g1, align 4
  %g2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 7, ptr %g2, align 4
  %g3 = getelementptr inbounds i32, ptr %p, i64 3
  store i32 7, ptr %g3, align 4
  ret void
}

define void @f_i32_4_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 3, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 4, ptr %g1, align 4
  %g2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 5, ptr %g2, align 4
  %g3 = getelementptr inbounds i32, ptr %p, i64 3
  store i32 6, ptr %g3, align 4
  ret void
}

define void @f_i32_8_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 7, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 7, ptr %g1, align 4
  %g2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 7, ptr %g2, align 4
  %g3 = getelementptr inbounds i32, ptr %p, i64 3
  store i32 7, ptr %g3, align 4
  %g4 = getelementptr inbounds i32, ptr %p, i64 4
  store i32 7, ptr %g4, align 4
  %g5 = getelementptr inbounds i32, ptr %p, i64 5
  store i32 7, ptr %g5, align 4
  %g6 = getelementptr inbounds i32, ptr %p, i64 6
  store i32 7, ptr %g6, align 4
  %g7 = getelementptr inbounds i32, ptr %p, i64 7
  store i32 7, ptr %g7, align 4
  ret void
}

define void @f_i32_8_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i32, ptr %p, i64 0
  store i32 3, ptr %g0, align 4
  %g1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 4, ptr %g1, align 4
  %g2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 5, ptr %g2, align 4
  %g3 = getelementptr inbounds i32, ptr %p, i64 3
  store i32 6, ptr %g3, align 4
  %g4 = getelementptr inbounds i32, ptr %p, i64 4
  store i32 7, ptr %g4, align 4
  %g5 = getelementptr inbounds i32, ptr %p, i64 5
  store i32 8, ptr %g5, align 4
  %g6 = getelementptr inbounds i32, ptr %p, i64 6
  store i32 9, ptr %g6, align 4
  %g7 = getelementptr inbounds i32, ptr %p, i64 7
  store i32 10, ptr %g7, align 4
  ret void
}

define void @f_i64_2_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 7, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 7, ptr %g1, align 8
  ret void
}

define void @f_i64_2_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 3, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 4, ptr %g1, align 8
  ret void
}

define void @f_i64_3_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 7, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 7, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 7, ptr %g2, align 8
  ret void
}

define void @f_i64_3_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 3, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 4, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 5, ptr %g2, align 8
  ret void
}

define void @f_i64_4_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 3, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 4, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 5, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 6, ptr %g3, align 8
  ret void
}

define void @f_i64_8_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 3, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 4, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 5, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 6, ptr %g3, align 8
  %g4 = getelementptr inbounds i64, ptr %p, i64 4
  store i64 7, ptr %g4, align 8
  %g5 = getelementptr inbounds i64, ptr %p, i64 5
  store i64 8, ptr %g5, align 8
  %g6 = getelementptr inbounds i64, ptr %p, i64 6
  store i64 9, ptr %g6, align 8
  %g7 = getelementptr inbounds i64, ptr %p, i64 7
  store i64 10, ptr %g7, align 8
  ret void
}

define void @f_float_4_same_nat(ptr %p) {
  %g0 = getelementptr inbounds float, ptr %p, i64 0
  store float 1.5, ptr %g0, align 4
  %g1 = getelementptr inbounds float, ptr %p, i64 1
  store float 1.5, ptr %g1, align 4
  %g2 = getelementptr inbounds float, ptr %p, i64 2
  store float 1.5, ptr %g2, align 4
  %g3 = getelementptr inbounds float, ptr %p, i64 3
  store float 1.5, ptr %g3, align 4
  ret void
}

define void @f_float_4_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds float, ptr %p, i64 0
  store float 0.5, ptr %g0, align 4
  %g1 = getelementptr inbounds float, ptr %p, i64 1
  store float 1.5, ptr %g1, align 4
  %g2 = getelementptr inbounds float, ptr %p, i64 2
  store float 2.5, ptr %g2, align 4
  %g3 = getelementptr inbounds float, ptr %p, i64 3
  store float 3.5, ptr %g3, align 4
  ret void
}

define void @f_float_8_same_nat(ptr %p) {
  %g0 = getelementptr inbounds float, ptr %p, i64 0
  store float 1.5, ptr %g0, align 4
  %g1 = getelementptr inbounds float, ptr %p, i64 1
  store float 1.5, ptr %g1, align 4
  %g2 = getelementptr inbounds float, ptr %p, i64 2
  store float 1.5, ptr %g2, align 4
  %g3 = getelementptr inbounds float, ptr %p, i64 3
  store float 1.5, ptr %g3, align 4
  %g4 = getelementptr inbounds float, ptr %p, i64 4
  store float 1.5, ptr %g4, align 4
  %g5 = getelementptr inbounds float, ptr %p, i64 5
  store float 1.5, ptr %g5, align 4
  %g6 = getelementptr inbounds float, ptr %p, i64 6
  store float 1.5, ptr %g6, align 4
  %g7 = getelementptr inbounds float, ptr %p, i64 7
  store float 1.5, ptr %g7, align 4
  ret void
}

define void @f_float_8_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds float, ptr %p, i64 0
  store float 0.5, ptr %g0, align 4
  %g1 = getelementptr inbounds float, ptr %p, i64 1
  store float 1.5, ptr %g1, align 4
  %g2 = getelementptr inbounds float, ptr %p, i64 2
  store float 2.5, ptr %g2, align 4
  %g3 = getelementptr inbounds float, ptr %p, i64 3
  store float 3.5, ptr %g3, align 4
  %g4 = getelementptr inbounds float, ptr %p, i64 4
  store float 4.5, ptr %g4, align 4
  %g5 = getelementptr inbounds float, ptr %p, i64 5
  store float 5.5, ptr %g5, align 4
  %g6 = getelementptr inbounds float, ptr %p, i64 6
  store float 6.5, ptr %g6, align 4
  %g7 = getelementptr inbounds float, ptr %p, i64 7
  store float 7.5, ptr %g7, align 4
  ret void
}

define void @f_double_2_same_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 1.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  ret void
}

define void @f_double_2_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 0.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  ret void
}

define void @f_double_3_same_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 1.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  %g2 = getelementptr inbounds double, ptr %p, i64 2
  store double 1.5, ptr %g2, align 8
  ret void
}

define void @f_double_3_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 0.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  %g2 = getelementptr inbounds double, ptr %p, i64 2
  store double 2.5, ptr %g2, align 8
  ret void
}

define void @f_double_4_same_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 1.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  %g2 = getelementptr inbounds double, ptr %p, i64 2
  store double 1.5, ptr %g2, align 8
  %g3 = getelementptr inbounds double, ptr %p, i64 3
  store double 1.5, ptr %g3, align 8
  ret void
}

define void @f_double_4_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 0.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  %g2 = getelementptr inbounds double, ptr %p, i64 2
  store double 2.5, ptr %g2, align 8
  %g3 = getelementptr inbounds double, ptr %p, i64 3
  store double 3.5, ptr %g3, align 8
  ret void
}

define void @f_double_8_same_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 1.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  %g2 = getelementptr inbounds double, ptr %p, i64 2
  store double 1.5, ptr %g2, align 8
  %g3 = getelementptr inbounds double, ptr %p, i64 3
  store double 1.5, ptr %g3, align 8
  %g4 = getelementptr inbounds double, ptr %p, i64 4
  store double 1.5, ptr %g4, align 8
  %g5 = getelementptr inbounds double, ptr %p, i64 5
  store double 1.5, ptr %g5, align 8
  %g6 = getelementptr inbounds double, ptr %p, i64 6
  store double 1.5, ptr %g6, align 8
  %g7 = getelementptr inbounds double, ptr %p, i64 7
  store double 1.5, ptr %g7, align 8
  ret void
}

define void @f_double_8_diff_nat(ptr %p) {
  %g0 = getelementptr inbounds double, ptr %p, i64 0
  store double 0.5, ptr %g0, align 8
  %g1 = getelementptr inbounds double, ptr %p, i64 1
  store double 1.5, ptr %g1, align 8
  %g2 = getelementptr inbounds double, ptr %p, i64 2
  store double 2.5, ptr %g2, align 8
  %g3 = getelementptr inbounds double, ptr %p, i64 3
  store double 3.5, ptr %g3, align 8
  %g4 = getelementptr inbounds double, ptr %p, i64 4
  store double 4.5, ptr %g4, align 8
  %g5 = getelementptr inbounds double, ptr %p, i64 5
  store double 5.5, ptr %g5, align 8
  %g6 = getelementptr inbounds double, ptr %p, i64 6
  store double 6.5, ptr %g6, align 8
  %g7 = getelementptr inbounds double, ptr %p, i64 7
  store double 7.5, ptr %g7, align 8
  ret void
}

define void @f_i64_4_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 7, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 7, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 7, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 7, ptr %g3, align 8
  ret void
}

define void @f_i64_4_zero_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 0, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 0, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 0, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 0, ptr %g3, align 8
  ret void
}

define void @f_i64_8_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 7, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 7, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 7, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 7, ptr %g3, align 8
  %g4 = getelementptr inbounds i64, ptr %p, i64 4
  store i64 7, ptr %g4, align 8
  %g5 = getelementptr inbounds i64, ptr %p, i64 5
  store i64 7, ptr %g5, align 8
  %g6 = getelementptr inbounds i64, ptr %p, i64 6
  store i64 7, ptr %g6, align 8
  %g7 = getelementptr inbounds i64, ptr %p, i64 7
  store i64 7, ptr %g7, align 8
  ret void
}

define void @f_i64_8_zero_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 0, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 0, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 0, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 0, ptr %g3, align 8
  %g4 = getelementptr inbounds i64, ptr %p, i64 4
  store i64 0, ptr %g4, align 8
  %g5 = getelementptr inbounds i64, ptr %p, i64 5
  store i64 0, ptr %g5, align 8
  %g6 = getelementptr inbounds i64, ptr %p, i64 6
  store i64 0, ptr %g6, align 8
  %g7 = getelementptr inbounds i64, ptr %p, i64 7
  store i64 0, ptr %g7, align 8
  ret void
}

define void @f_i64_16_same_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 7, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 7, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 7, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 7, ptr %g3, align 8
  %g4 = getelementptr inbounds i64, ptr %p, i64 4
  store i64 7, ptr %g4, align 8
  %g5 = getelementptr inbounds i64, ptr %p, i64 5
  store i64 7, ptr %g5, align 8
  %g6 = getelementptr inbounds i64, ptr %p, i64 6
  store i64 7, ptr %g6, align 8
  %g7 = getelementptr inbounds i64, ptr %p, i64 7
  store i64 7, ptr %g7, align 8
  %g8 = getelementptr inbounds i64, ptr %p, i64 8
  store i64 7, ptr %g8, align 8
  %g9 = getelementptr inbounds i64, ptr %p, i64 9
  store i64 7, ptr %g9, align 8
  %g10 = getelementptr inbounds i64, ptr %p, i64 10
  store i64 7, ptr %g10, align 8
  %g11 = getelementptr inbounds i64, ptr %p, i64 11
  store i64 7, ptr %g11, align 8
  %g12 = getelementptr inbounds i64, ptr %p, i64 12
  store i64 7, ptr %g12, align 8
  %g13 = getelementptr inbounds i64, ptr %p, i64 13
  store i64 7, ptr %g13, align 8
  %g14 = getelementptr inbounds i64, ptr %p, i64 14
  store i64 7, ptr %g14, align 8
  %g15 = getelementptr inbounds i64, ptr %p, i64 15
  store i64 7, ptr %g15, align 8
  ret void
}

define void @f_i64_16_zero_nat(ptr %p) {
  %g0 = getelementptr inbounds i64, ptr %p, i64 0
  store i64 0, ptr %g0, align 8
  %g1 = getelementptr inbounds i64, ptr %p, i64 1
  store i64 0, ptr %g1, align 8
  %g2 = getelementptr inbounds i64, ptr %p, i64 2
  store i64 0, ptr %g2, align 8
  %g3 = getelementptr inbounds i64, ptr %p, i64 3
  store i64 0, ptr %g3, align 8
  %g4 = getelementptr inbounds i64, ptr %p, i64 4
  store i64 0, ptr %g4, align 8
  %g5 = getelementptr inbounds i64, ptr %p, i64 5
  store i64 0, ptr %g5, align 8
  %g6 = getelementptr inbounds i64, ptr %p, i64 6
  store i64 0, ptr %g6, align 8
  %g7 = getelementptr inbounds i64, ptr %p, i64 7
  store i64 0, ptr %g7, align 8
  %g8 = getelementptr inbounds i64, ptr %p, i64 8
  store i64 0, ptr %g8, align 8
  %g9 = getelementptr inbounds i64, ptr %p, i64 9
  store i64 0, ptr %g9, align 8
  %g10 = getelementptr inbounds i64, ptr %p, i64 10
  store i64 0, ptr %g10, align 8
  %g11 = getelementptr inbounds i64, ptr %p, i64 11
  store i64 0, ptr %g11, align 8
  %g12 = getelementptr inbounds i64, ptr %p, i64 12
  store i64 0, ptr %g12, align 8
  %g13 = getelementptr inbounds i64, ptr %p, i64 13
  store i64 0, ptr %g13, align 8
  %g14 = getelementptr inbounds i64, ptr %p, i64 14
  store i64 0, ptr %g14, align 8
  %g15 = getelementptr inbounds i64, ptr %p, i64 15
  store i64 0, ptr %g15, align 8
  ret void
}
