# -Os trials: COMBINER-OS decided only on the chosen variant (card, 2026-12-19)

bintree c -Os on x86_64 is 243 B where the best order of the trials gives 241 B. It is below the best reference (clang 20.1.8: 264 B, gcc 13.4: 319 B). Review 2027-01-14.

Measured with `LLRM_NO_ROTATE_MORE_TRIAL` and `LLRM_NO_COMBINER_TRIAL`. The trials run in a fixed order (`driver/trial.rs`). The size trials, rotation-hot among them, are built and kept where they pay. COMBINER-OS-TRIAL (`with_leaf_trial`) then runs once, on the variant the others chose.

| Build | Bytes |
|---|---|
| unrotated, no combiner rule | 244 |
| unrotated, combiner rule lifted | 241 |
| rotation-hot kept | 243 |
| rotation-hot, combiner rule lifted | not smaller (put back) |

With HC1 lifting a zero both ways end with (the zero-edge rule), rotation-hot costs 1 B less than the unrotated build without the combiner rule, so it is kept. The combiner rule saves 3 B on the unrotated build only, but by then the variant is fixed. Without the zero-edge rule, rotation-hot costs 3 B more, is put back, and the combiner rule gives 241 B.

Fix candidate: decide COMBINER-OS also on the base when a size trial was kept, and keep the smaller. That costs one more assembly for each affected module. It is a shared driver change: before proposing it, measure the compile time at -Os on x86_64 and m32 and the -Os bytes on every target.
