---
architecture-index: Recursion rows (D10)
architecture-order: 9100
---

# Recursion rows

D10 of [inline cost](../../crates/opt/llrm-transforms/src/inlinecost.rs): a tree-recursive function is copied into itself as gcc's [`recursive_inlining`](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/ipa-inline.cc#L1645) does, to depth 3 (gcc: 8), 150 `gcc_insns` (gcc: 450, [params.opt](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/params.opt#L549)) and the call's frequency over the entry's above 10% ([`want_inline_self_recursive_call_p`](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/ipa-inline.cc#L991), [L1067](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/ipa-inline.cc#L1067)), only where its distinct self-calls average one or more per call (a tree), not at -Os. Measured with the installed gcc 13.4.0 binary's `-Q --help=params`; the cited source is 13.3.0 (same defaults).

Where it runs, and why there: the pin runs the function specializer inside IPSCCP, before its inliner ([PassBuilderPipelines.cpp:1228](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Passes/PassBuilderPipelines.cpp#L1228), the inliner pipeline at [L1331](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Passes/PassBuilderPipelines.cpp#L1331)), and tail-call elimination in the function simplification pipeline inside it ([L688](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Passes/PassBuilderPipelines.cpp#L688)). Here ipa-cp's second round is the interprocedural step after the walk, so the copies made in the walk enlarged `chop` before ipa-cp priced its clones (recchop -O3: 4 defines against 12, 6368 clocks against 6209). DEVIATE from the pin's TRE slot: a tree-recursive function is marked in the walk (`tre-deferred`), skips tail-call elimination there, and gets its copies and then its elimination at the end of the interprocedural step (`walk::SelfInline`). Linear recursions keep the pin's order (a tail-recursive callee is a loop before its caller inlines it, #3256).

Cleanup (D10, third part; DEVIATE from the pin; owner w10-instcombine; exit: remove the second Simplify run when D10's admission can run the cleanup in the pin's inline-then-cleanup order, or when the pin-faithful order gives fib/x_fib at or below main's 227171 without it; review 2026-11-30: re-measure fib/x_fib/rectwo clocks, and if neither exit is reachable it becomes a permanent numbered DEVIATE with this evidence restated): a body that got copies runs the Simplify list twice (`walk::SelfInline`). The pin has no such second run: its function simplification pipeline runs once on a function in the CGSCC walk (`NoRerun`, [PassBuilderPipelines.cpp:1047](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Passes/PassBuilderPipelines.cpp#L1047)), and it never has self-copies to clean (LLVM refuses a recursive callee). gcc cleans the copies with the passes after `pass_ipa_inline` (FRE and PRE run again, `passes.def`). Here the list runs GVN before jump threading, and the copies' paths are joined by the threading, so run once each copy repeated the calls of the copies that dominate it (fib -O2, depth 3: 154398 clocks, 1426 spills, 12 calls; run twice 14802 clocks, 0 spills). Rows pair at -O1/-O2/-O3/-Os: fib and x_fib -O2/-O3 154398 to 14802, frames -15.6%, rectwo -0.3%, nothing else changes, QCport identical. Answers: the rows' fib, x_fib and frames print the same values as gcc and clang at every level (6765, 6765, 616371). fib -O2 is 14802 clocks against gcc's 210636 and clang's 362808: the calls are pure, and sharing them across the copies makes the recursion cheaper than a tree walk, which neither compiler does.

Clocks / bytes of the kernel, i486 model, `tools/rows/row.sh`; main is `854bb7efc`, base is `feat/parity` `3d08fbe4d`. `>` marks a row above main (clocks).

| row | level | main | base | this |
|---|---|---|---|---|
| fib | -O2 | 227171 / 537 | 334157 / 88 > | 154398 / 392 |
| rectwo | -O2 | 612458 / 538 | 1798940 / 104 > | 597725 / 552 |
| x_hanoi2 | -O2 | 206977 / 226 | 251983 / 280 > | 164043 / 1048 |
| queens | -O2 | 175007 / 193 | 161556 / 216 | 161489 / 280 |
| recchop | -O2 | 6955 / 181 | 7729 / 184 > | 6530 / 1112 |
| hanoi | -O2 | 96 / 125 | 188 / 72 > | 180 / 88 > |
| bintree | -O2 | 63391 / 291 | 78382 / 316 > | 77564 / 988 > |
| quicksort | -O2 | 190328 / 343 | 208032 / 348 > | 192307 / 1228 > |
| x_mergesort | -O2 | 65146 / 495 | 91979 / 539 > | 84786 / 907 > |
| recpow | -O2 | 430457 / 888 | 443527 / 299 > | 432936 / 411 > |
| recsum | -O2 | 77291 / 83 | 79296 / 91 > | 79296 / 91 > |
| fib | -O3 | 227171 / 537 | 334157 / 88 > | 154398 / 392 |
| rectwo | -O3 | 612458 / 538 | 1798940 / 104 > | 604421 / 552 |
| x_hanoi2 | -O3 | 134926 / 1475 | 251983 / 280 > | 164043 / 1048 > |
| queens | -O3 | 94766 / 2670 | 152238 / 789 > | 151838 / 757 > |
| recchop | -O3 | 5946 / 1450 | 6209 / 5402 > | 5932 / 5113 |
| hanoi | -O3 | 96 / 125 | 188 / 72 > | 180 / 88 > |
| bintree | -O3 | 58251 / 1086 | 75992 / 332 > | 75189 / 1004 > |
| quicksort | -O3 | 178429 / 1697 | 213378 / 564 > | 200374 / 1588 > |
| x_mergesort | -O3 | 65146 / 495 | 91979 / 539 > | 84910 / 955 > |
| recpow | -O3 | 430457 / 888 | 434368 / 315 > | 424974 / 427 |
| recsum | -O3 | 77291 / 83 | 79296 / 91 > | 79296 / 91 > |

ipa-cp clones are off at -O3 unless the target says otherwise (on at -Omax and under `-fipa-cp-clone`; x86-m32 and x86-m64 make none since 2026-11-26): the pin makes none. recchop -O3 is 101 lines of assembly with three procs where the clones made 1378 and eleven; the recchop -O3 row above predates this and its clocks and bytes are not re-measured.

No row is above base in clocks at any level (34 below, 10 equal of the 44 rows of the recursion programs at -O1/-O2/-O3/-Os); recchop -O3 is under main (5932 against 5946). Clocks go down and bytes go up on the rows that gain: fib 537 to 392 bytes is both, x_hanoi2 and recchop trade 4-7x bytes for clocks, and the three loop-bearing rows (bintree, quicksort, x_mergesort) pay 3-5x main's bytes for 0-8% clocks against base.

Limits, depth 3 (before the move above): budget 60 / 100 / 150 / 450 `gcc_insns` give fib 207179 / 132006 / 132006 / 132006 and rectwo 1489763 / 876030 / 530081 / 530081, so 150 is the smallest that keeps both under main. gcc's depth 8 and 450 give fib 227940 / 1736 B and bintree 2876 B. Differences from gcc: the copies are made depth first, gcc's by a heap of edges ordered by badness; gcc's `peeling` and cold-edge checks are not translated.

Peeling (D10, second half): a recursive callee inlined into another function has its own call inlined in the copy, as gcc's [`inline_small_functions`](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/ipa-inline.cc#L2237) does for an edge whose caller is a copy of the callee. [`want_inline_self_recursive_call_p`](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/ipa-inline.cc#L1033) compares the edge's frequency with that of the call that made the outermost copy, which is the calls to itself per call to the power of the copies deep, with 1 - 1/8 squared once for each copy before it where the body has more than one call to itself (DEVIATE: their copies grow as the calls to the power of the depth, which the squaring bounds; with one call they grow by one a level, and without the squaring hanoi goes from 133 to 103 clocks, 152 to 184 bytes, main 96 / 125, and no row is worse than with it); here the copy is peeled while that is below the limit, a copy adds at most `max-inline-insns-auto` (15) `gcc_insns`, and the copies of one call add at most 450, gcc's recursive growth limit (DEVIATE: gcc has no such cap on peeling; two calls in exclusive branches double the copies at each level, recpow -O1 32 copies and 8203 bytes); not at -Os. DEVIATE: gcc reads the one edge, here the function's calls to itself per call, so a tree (fib 1, bintree 1.25) is never peeled (peeling every edge doubled bintree's copy at each level: -O2 77666 against 77564 clocks, 988 to 1276 bytes).

Ruling (oversight, 2026-10-22): D10 stays a numbered DEVIATE, depth 3 and cap 450 kept, recpow -O1 the priced row (compile 49 to 461 M, bytes 5547 against main's 293, clocks 454246 against main's 504509), the 13 rows above main at depth 3 open with owners; owner w10-instcombine; review 2026-11-30. (1) The bar is main, rectwo -O2 on the same 486 model: main 612458, here 595829, gcc 555823, clang 1823245. (2) The rule stays cost-based: the target's `gcc_insns` size (150), the call frequency over the entry's (10%), the depth bound (3) and the growth cap (450), never a shape of rectwo. (3) Compile price below; if it grows, the depth bound is priced in rows, D10 is not dropped. (4) hanoi and recsum chains wait for #3422 (SimplifyCFG conditional-branch value comparisons).

Price (dist `llrm-c`, D10 off = no peeling, no deferral, no copies, md5 01ba1bd6bf1e, on = c3a2400886 a74fd21357d0, instructions:u min of 3, -O2, -m32 -march=i486): d_faces 1261 M both (D10 never fires; same -O3 1331 M), QCport 65 modules identical at every level (tools/rows/qcport.py), objsweep m16+m32 over 71 programs: 74 of 568 objects change, all in 15 recursion programs (none at -Os). Compile Ir off to on: rectwo 34.4 M to 71.5 M, hanoi 23.9 to 35.4, fib 34.3 to 62.2, bintree 68.5 to 122.0, quicksort 89.9 to 293.4, recpow 55.9 to 206.7, x_mergesort 85.2 to 153.0. Object bytes m32 -O2: rectwo 1243 to 3733, fib 964 to 1950, recpow 3139 to 11559. Clocks -O2 off to on: fib 334138 to 14802, rectwo 1798922 to 595829, hanoi 180 to 103, frames 6664624 to 4419841.

Depth and cap table (full: [recursion-depth-table.txt](recursion-depth-table.txt); 15 programs, -O1/-O2/-O3, main beside each; one dist binary with the depth and the peeling cap read from the environment, patch d10-knobs.patch, md5 836bbe564b03; rows by tools/rows/run8.sh, compile Ir by `perf stat instructions:u`, min of 3). Settings d0-p0 (off), d1, d2, d3 at cap 450, d3 at cap 300 and 600. No setting keeps every row at or below main: rows above main on clocks are 33 (off), 17 (d1), 14 (d2), 13 (d3, any cap); every one of them is above main with D10 off too, none is made by a setting. Blocking rows at d3: bintree -O2/-O3, hanoi -O2/-O3 (103 against 96), quicksort -O2/-O3, recfloat/recmany/recsum -O1, x_hanoi2 -O3, x_mergesort -O1..-O3. Depth 2 against 3 (-O2): rectwo 451151 against 595829, x_hanoi2 148561 against 164043, recchop 5894 against 6530, fib 30659 against 14802 (main 227171), bintree 78528 against 77564, quicksort 196982 against 194727; compile Ir: quicksort 255.7 M against 294.7, rectwo 47.5 against 72.8, bintree 95.4 against 123.3. The cap (300, 450, 600) moves only recpow -O1: clocks 478056 / 454246 / 448578 (main 504509), bytes 3931 / 5547 / 7259 (main 293), compile Ir 332 / 461 / 614 M.

Why depth 3 stays (measured: depth 0 to 3, -O2 clocks, after the cleanup): rectwo 1798951 / 2568165 / 451151 / 595829 (main 612458), x_hanoi2 251979 / 179631 / 148561 / 164043 (main 206977). Past depth 2 the copies still repeat a pure call on paths of which neither dominates the other (rectwo: `paths(n-3, m-1)` in two arms), a partial redundancy; the pin's GVN-PRE does not move calls and these recursions are not `willreturn`, so a call cannot be hoisted. Neither can the pin remove it, so these rows stay as they are. bintree, quicksort and x_mergesort clocks hardly move with the depth (bintree 78359 with no copies, 77564 at depth 3, main 63391): their gap is not D10 (splitkit-split-cost-row).

OPEN, above main and not made worse than base by this change, with what the assembly of main and of this shows (`-S`, -O2, i486):

- **x_hanoi2 -O3** (164043 against main's 134926; owner w10-instcombine, 2026-11-06): not D10: no depth reaches main (best 148561 at depth 2); main's -O3 does something else with the recursion, to be read in its assembly.
- **hanoi** (96 against 103; owner w10-instcombine, 2026-10-30): main peels the linear recursion `2 * hanoi(n-1) + 1` five levels into compare-and-add chains (+53 bytes). Peeling is in (above), eight levels here (180 to 163 to 133 to 103 clocks, 88 to 184 bytes); what is left is the shape of the copies, not their depth.
- **recsum** (79296 against 77291; owner w12, 2026-10-30): no recursion left. Main's loop exits on the scaled counter (`add ebx, -3; jne`); this keeps `n` as a second counter (`dec ebx`) beside `3n`, one more register and instruction a trip. Linear function test replacement of an induction variable used only by the exit test: LSR row #3075.
- **quicksort** and **x_mergesort** (owner greedy-subreg, 2026-11-06): at base and in main the calls and blocks are the same shape (4 calls and 142 / 155 lines for quicksort); main's gap is the partition and merge loop bodies, not the recursion. Backend loop code (spills in the nest): the regalloc and splitkit rows.
- **bintree** (owner greedy-subreg, 2026-11-06): main turns the last call into a loop (`jne` back to the entry, accumulator in memory) and keeps one call, 291 bytes; base does the same at 316 bytes and 78382 clocks, so the gap is the body's frame (main 8 bytes and 4 pushes, this 32 bytes and 4 pushes), again register allocation.

recpow was +3.7% at -O2 until the tree term (0.625 calls per call) left it alone.

## DEVIATE REC-1: recursive inlining is a flag, off by default

The pin's inliner does not copy a callee that calls itself into its caller (`IsRecursiveCall`, `AllowRecursiveCall` off); llrm's default now refuses it too (REC-2). gcc's `recursive_inlining` and peeling (above) copy it into itself and into its callers, nine levels deep, which is not the pin's behaviour: hanoi's two identical calls became one by CSE, then `bench_hanoi` took nine copies of `hanoi` and a lookup table for `n < 9`, 40 instructions where gcc runs 35,764 and the pin's clang 249,852 (the 2026-10-23 bench table). The three mechanisms (copies of a function in itself, peeling of a recursive callee's own call in the copy, and the deferral of its tail-call elimination until the copies are made) are `-finline-recursive` (`Threshold::recursive`), off by default; `walk::tests::test_the_default_does_not_copy_a_recursive_callee` and `test_only_a_tree_recursion_waits_for_its_tail_call_elimination` pin the default. Owner: w-8 (flag); w-6 owns the rows above. Exit: the pin-faithful order of inlining and cleanup reaches the rows above without the flag, or the user turns it on.

Not covered by the flag: nothing. A call with a constant argument was inlined again on later rounds only because the callee itself was inlined once and its loop unrolled; the callee is refused now (REC-2).

REC-1 update (2026-10-31, w9): the real-mode target takes a bounded recursion without the flag, at speed only: `Tti::recursive_inlining` (m16: depth 2, a recursive body of at most 14 `gcc_insns`, the 150 `gcc_insns` growth budget and the peeling limits unchanged), so the walk prices a recursive callee (`AllowRecursiveCall`, pin: [`IsRecursiveCall`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/InlineCost.cpp#L2551)) only up to that size and `SelfInline` copies it to that depth. The cap is gcc's `max-inline-insns-auto` 15 ([params.opt:545](https://github.com/gcc-mirror/gcc/blob/releases/gcc-13.3.0/gcc/params.opt#L545)) less one: bintree's body is 15 and its copies grow it 273 to 702 B. Measured m16 -O2 i386 (clocks/bytes; main 854bb7efc4): hanoi 199/37 to 92/71 (107/113), fib 356059/60 to 17585/152 (298686/282), rectwo 2382380/80 to 326601/259 (1765045/421), frames 9280596/169 to 6433661/338 (8807338/430); depth 3 or a cap of 16 or more: rectwo 540 B, bintree 956 B. Compile Ir at -O2 x1.17 to x1.30 on these rows, x1.00 to x1.03 elsewhere; -Os, other targets and `pin_tuned` unchanged. Bounds: the copies need inlining on (nib and BASIC pass `-fno-inline-functions`: frames and fib nib stay 186 and 63 B, as gcc's early inliner takes no uninlined-declared call without it), and the cap counts a body's loops at ten trips (`gcc_work`; a body above it is not copied and keeps its tail-call elimination at the pin's slot: recchop 10242 clocks, 11310 with the deferral). The four rows above are -O2 byte rows, each below main, with clocks at or past it. Exit: the user's decision on REC-1, or the pin-faithful order reaching these rows.

REC-1 update (2026-11-01, x86-m16): the real-mode target takes no recursion by default (`recursive_inlining: None`; owner x86-m16, review 2026-11-10). Bar rows, m16 i486, recursion on / off (bytes, clocks; best of bcc/tc/tcpp): fib -O2 152 / 60 B, 17585 / 356059 clk (83 B, 875663); rectwo -O2 259 / 80, 326601 / 2382380 (104, 5299543); frames -O2 338 / 169, 6433661 / 9280596 (251, 25079814); recgcd -O1 254 / 132, 101074 / 114378 (150, 203809). On, each is past the best competitor in bytes; off, all 8 changed rows (144 measured, c, -O1/-O2/-O3) beat it in both counters. Trade: clocks give back up to 20x against the copies, still ahead of every competitor. `-finline-recursive` keeps the copies.

## DEVIATE REC-2: x86-m32 and x86-m64 copy a tree recursion at -O2 and -O3

Owner w10; review 2026-12-01. The pin copies no recursive callee ([`IsRecursiveCall`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/InlineCost.cpp#L2551)); gcc 15.2 does (`recursive_inlining`, ipa-inline.cc). The flat x86 targets state `Tuning::recursive_inlining` (8, 450), gcc's `max-inline-recursive-depth` and `max-inline-insns-recursive`, and `Tuning::recursive_edge_growth` (15, 30), `max-inline-insns-auto` at -O2 and -O3 read as the edge growth `gcc_size - 6` (`inline::recursive_edge_growth`; fib 12/6, quicksort 34/25-28, bintree walk 23/15-22 in gcc's dump). -Os never copies. Measured m32 (486 table, clocks/bytes, entry off to on): fib -O2 334151/69 to 240256/469, rectwo -O2 1798935/79 to 1688430/717, recpow 435757/310 to 383009/1439, hanoi 170/51 to 75/77; quicksort stays at -O2 and grows at -O3, as gcc's. Open, not claimed: rectwo -O2 is 3x gcc's clocks, queens -O3 needs the peeling case (gcc 94851 clocks), and gcc leaves bintree -O2 alone. Exit: the pin gains recursive inlining, or the review date.

## Open rows beside REC-1

- **REC-2, owner w10-instcombine, closed:** `int main(void){ report(fib(30)); }`, `-m32 -march=i486 -O2`: the pin's clang (24.0.0git d1106deb71cc) leaves 1 call of `fib` in `main` and 1 in `fib` (2 and 2 with the default PIC base thunks counted). llrm inlined `fib` once, tail-call elimination had made it a loop, and the loop was unrolled: 15 calls in `main`. The walk's cost model now refuses a callee that calls itself unless `-finline-recursive` (`InlineParams::allow_recursive_call`); `walk::tests::test_a_callee_that_calls_itself_is_not_inlined_unless_recursion_is_on` pins it. Effect (pair, 15 recursion programs): code bytes -O2 geomean 1.1959 -> 0.9115 of min(gcc, clang), clocks within 0.02%.
- **REC-3, owner w10-instcombine, closed by REC-2:** `recchop` -O2 code was 1048 bytes by default against the pin's 191; with the callee refused it is 184.

## Tail-recursion elimination at m16 -Os (w9, 2026-10-26)

`recchop` is 158 B on main, 169 B on parity `19a593cf2`, 153 B with `-fno-optimize-sibling-calls`: the pin's `TailCallElim` makes the last `chop` a loop and three values (`lo`, `mid`, the sum) cross the other call. Over the whole c/nib/qb corpus at -Os m16 (`sz4.py`, with and without the flag): the pass shrinks 33 program variants by 1725 B and grows 24 by 390 B, net -1335 B. Its growers are `recchop` (+16), `idiv_loop_os` (+27), `flat_arith` (+22), `tail_calls` (+13), `frames` (+7), `rectwo`, `fib`, `quicksort.nib`; no single property separates them from the winners (`bintree`, `recsum`, `recgcd`, `recfloat`, `quicksort.c`). A gate on the pass would give up the wins; the growth is spill code in the loop it makes, which the allocation rows own. Not a DEVIATE.

## REC-1 priced copies (2026-11-01, owner w9)

`Tti::priced_self_inlining` replaces the literals 14 and 2 at m16 real mode: a level of self-copies is made while its saved call clocks are worth its bytes at `speed_milliclocks_per_byte`. The first level must pay `COPY_MARGIN` (4) times over. The margin is a fit, a tracker row: key fib, frames, rectwo (growth/gain 0.21 or less) against quicksort, bintree, recchop (0.28 or more). Replacement: a margin from the sheet's loop trips and call price, by 2026-11-13.

## Open rows, x86-m32 -O3 (2026-11-05, owner x86-m32, exit 2026-11-20)

Against gcc 15 -O3 on the vsgcc harness (486 clocks): the copies alone do not close them; gcc first clones the function on constant arguments (ipa-cp), then inlines recursively. Cloner: llrm-w2-memops. Card: m32-rec-queens-o3-card-2026-11-05 in the handoff notes (copies of `place`: 251 -> 1471 B, clocks -0.3%, not landed).

- **REC-1:** queens, 154117 vs 94851 clk. gcc: `place.constprop.N` for row = 0, 1, 2, ..., each inlined into the previous, then 8 recursive inlines.
- **REC-2:** rectwo, 1230664 vs 555904 clk. gcc: `paths/5` clone on `n != 0`, then 8 recursive inlines; hand-specialised ours is still 2.3x gcc.
- **REC-3:** x_hanoi2, 167712 vs 120944 clk.
- **REC-4 (tried, not landed, 2026-11-05):** the O3 pair `(450, 450)` for `recursive_inlining_growth` (O3 is `(450, 150)`), A/B on release/next 2971106fb0, 8 cells of 284 change; net = clocks + 0.312 B (data included): fib and x_fib 234537 -> 97919 (+493 B), frames 5970838 -> 5024860 (+493 B), x_hanoi2 168023 -> 163783 (+1659 B); worse: bintree 60835 -> 62774 (+1878 B), quicksort 202006 -> 208234 (+1668 B), recchop 6255 -> 7038 (+2300 B), rectwo 1230940 -> 1416540 (+1206 B, +185k clk). Mixed, so O3 keeps 150. Ours already beats clang -O3 on clocks in the four worse cells (bintree 60475 vs 73587, quicksort 221218 vs 239181, recchop 5727 vs 7088, rectwo 1230664 vs 1823245), not on bytes; the gap left is to gcc and rests on its cloning (REC-1, REC-2).

## REC-2 update (2026-11-05, x86-m32): the tail call goes first at -O3

`Tti::recursive_tre_first` (-O2, -O3) is (false, true) for x86-m32; every other target (x86-m64 included, its tuning is its own) keeps the D10 order. gcc runs `pass_tail_recursion` before `pass_ipa_inline` ([passes.def:97 and :164](https://github.com/gcc-mirror/gcc/blob/releases/gcc-15.2.0/gcc/passes.def#L97)), so its copies are of the loop and nest; the pin copies no recursion. Measured, one binary, executed, 16 programs x O1/O2/O3/Os (128 rows, all ok; record ab17.jsonl of the x86-m32 A/B): -O3 rectwo 1230664 -> 466986 clk (880 -> 1112 B, gate +674770 -> -88836), recchop +59 -> -800, x_hanoi2 and bintree better, nothing passes -> fails; O1 and Os identical.

- **REC-6, owner x86-m32, exit 2026-11-20:** -O2 keeps the tree's copies. Cause: GVN and jump threading merge the pure same-argument calls across the copies of the two-call body (fib 24 call sites, 57,077 executed instructions); the loop copies cannot merge across iterations (7 sites, 171,973), so TRE-first at -O2 turns fib 99618 -> 228901 clk and x_fib 99618 -> 228901 (gate -110986 -> +18142, -127950 -> +1178). rectwo -O2 is 1965 B / 1449397 clk against gcc's 849 B / 555823 (+893922). Exit: a mechanism that merges the pure calls of the loop copies, or the O2 cell closes.
- **REC-7, owner x86-m32, exit 2026-11-20:** x_hanoi2 -O3 (+34274) and bintree -O3 (+5976) stay over the bar after the change. Cause not yet traced; the TRE-first copies are bigger (x_hanoi2 993 -> 1299 B, bintree 1150 -> 889 B) against gcc's.

- **REC-7, owner x86-m32, exit 2026-11-27:** the copies are 2 deep at -O2 (`Tuning::recursive_inlining_depth`), gcc's 8 stays at -O3. Sweep depth 2/3/4/6/8 over the 16 recursion programs: -O2 rectwo 1449397/1965 B -> 347314/277 (gcc 555823/849), fib 99618/962 -> 19993/215, frames 5035113 -> 4585856; nothing else at -O2 moves. -O3 prefers 8 (rectwo 466986 vs 702318 at 2). A/B vs release/next: 4 cells, all better; m16/m64 identical.

## REC-8 (2026-11-09, x86-m32): -O3 copies a recursion as -O2 does

`recursive_tre_first` is (false, false) and `recursive_inlining_depth` (2, 2) for x86-m32; -O3 had (true) and 8 (REC-2, REC-7 as priced before depth 2 existed at -O2). 12 recursion programs, native `instructions:u` net of an empty program: -O2 3930 B / 2.349 M; the old -O3 9486 B / 3.473 M; the -O2 policy at -O3 6291 B / 2.334 M. vsgcc harness, 15 programs, 486 clocks: -O3 8,069,135 -> 6,303,617 clk, 10769 -> 7392 B. Better: fib and x_fib -208,908 clk each, frames -1,209,876, rectwo -145,543 (-825 B), quicksort -1,884. Worse than before at -O3, at the 0.3125 clk/B rate (net of the bytes saved):

- **O3-REC-BINTREE, owner x86-m32, exit 2026-11-14:** bintree +4,457 clk-equivalent (+4,527 clk, -224 B).
- **O3-REC-HANOI2, owner x86-m32, exit 2026-11-14:** x_hanoi2 +4,752 (+4,868 clk, -370 B).
- **O3-REC-RECCHOP, owner x86-m32, exit 2026-11-14:** recchop +33 (+206 clk, -554 B).

Cause of all three: a fixed depth. Fix: the priced copy depth (`priced_copy_depth`, REC-1) at m32 -O3, a table-driven price. Fix-forward on release/next, not a waiver for main.
 -O1, -Os and -O2 objects are byte-identical (196 of 196 each).

## REC-9 retired (2026-12-04, arm64)

`Tti::peels_linear_recursion` (a linear recursion called from another function peeled into it, as gcc) is gone; the pin refuses a recursive callee and arm64 now does too, apart from REC-1's copies. Off against on, 12 recursion programs at -O2/-O3: instructions identical, recpow included (the row's 67,475 -> 42,666 does not reproduce); QB arm64 only module.c, which retiring grows by 48 B (O2) / 232 B (O3) (`modu_unreached` 308 -> 356 B). arm64 keeps REC-1/2/7: without them 1.52x geomean instructions on the 12 programs (fib 17x, rectwo 4.4x) for +0.15% (O2) / +0.30% (O3) QB bytes (rtinit +420 B, ast.c +720 B); a known loss by bytes at O2/O3.

## DEVIATE CP-1 (2026-11-10, x86-m32-bytes): cloning runs to a fixed point before the walk

The pin's `FunctionSpecializer` solves, specialises and solves again before the CGSCC walk ([FunctionSpecialization.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp), `MaxClones` 3, iterations `func-specialization-max-iters`); gcc finishes `ipa-cp` before `ipa-inline` ([passes.def](https://github.com/gcc-mirror/gcc/blob/releases/gcc-15.2.0/gcc/passes.def)). `walk::ModuleIpo` now solves and clones until no clone is made, so `f(row + 1)` in the clone for row names the clone for row + 1 and the walk inlines each into the one before it; before, one round ran and the chain came after the walk, never inlined (queens -O3 with `-fipa-cp-clone`: seven standing clones). One clone budget (`ipacp::Shared`, 8 per function) covers this step and the one after the walk. DEVIATE: the bound is 8 (gcc's `ipa-cp-max-recursive-depth`), the pin's 3. Owner x86-m32-bytes; exit 2026-11-27: the pricing of `ipacp` against clk + 0.3125 x bytes (frames, recchop, x_spill_store_order) and the per-target -O3 default. Flag off (the default) changes nothing: `cloned` returns first (compile Ir within 0.03% on six programs). Flag on, compile Ir base to this: queens 403 M to 4061 M, recchop 776 M to 1173 M, frames 137 M to 262 M, fib/jpeg_fixed/nbody_fixed +0.01%; the rounds are what the pricing of `ipacp` must bound. Flag-on -O3 m32, clk + 0.3125 x bytes over 121 programs, against the same tree with the flag off: 7 cells move, net -145.5k; the one worse is x_spill_store_order (+11.2k).

## IPACP-O2 ended 2026-11-18; IPACP-O3 row (owner x86-m32-b, exit 2026-11-20)

x86-m32 and x86-m64 no longer clone at -O2 (`Tti::ipa_cp_clones_at_o2`): neither gcc (`-fipa-cp-clone` on at -O3 only) nor the pin (no clone pass) does. QuickrBasic `repl.c` m32 -O2 16,336 -> 10,738 B (83 modules -5,904 B). Cost on the corpus (80 programs, O1-Os, release/next 1676d0fa55 against this): m32 -O2 queens 90,343 -> 152,405 clk (gcc15 161,503, clang 185,668: still ahead of both), bintree 58,795 -> 60,451 clk (gcc15 68,125); no cell falls behind a bar.

IPACP-O3 row: our recursive chain clones `read_file` eight times at -O3 where gcc 15 makes four and stops at evaluation 238 < 500 (gcc dump: time 25,605 / 193,579 / 3,871 / 682 / 144 units, hop frequency 0.945-2, local time 1.945). The formula is gcc's `propagate_effects`; the inputs are not: our hop frequency is 10-60 per level and our local time 8 units. Exit: per-hop calibration against gcc's dump, own PR with a fail-first test on the benefit.

The earlier IPACP-O2 rows follow (record only).

## IPACP-O2 rows (owner w10, ended 2026-11-18)

ipa-cp clones at -O2 on x86-m32 and x86-m64 (`Tti::ipa_cp_clones_at_speed`; arm64 states false since 2026-11-13: queens -O2 252 -> 2,260 B, counted cells at or below both bars 18/20 with clones against 19/19 without, -O3 26/16 against 27/16, frames +32 B and +5 k worse on both axes; the -O2 versus -O3 split for arm64 stays a note; gcc clones at -O3 only, gcc/opts.cc), net of clocks + 0.3125 B. At -O2 a copy must fold something: one that only makes a loop bound known waits for -O3 (`Threshold::cp_hint_clones`). A chain pays for every clone it credits (gcc `prop_size_cost`). IPACP-SHARED: a self-recursive function is not copied for a context several sites pass.

- Wins (full A/B, 121 m32, 78 m64, 80 arm64 programs): m32 -O2 queens -11.9 k clk, x_jpeg_fixed -42 k, bintree -1.6 k; m64 queens -12.5 k (-O2), -28.4 k (-O3); none worse at m32 -O2 or m64 (the arm64 part is removed, above).
- Worse, named cause: m32 -O3 frames +48 k (+1.05%) vs release/next. A copy with two callers is not inlined back and nothing merges the calls to one pure callee in different functions: m64 -O2 fib(20) ran fib(16) three times (+50%). Where release/next copied fib(24) and the clones were inlined back (m32 -O3) it gained 1%; the rule cannot tell them apart before inlining.
- Fix: price a chain by whether its clones are inlined back into one caller.

IPACP-LOOPS (the loop hint counted only up to `max-completely-peel-times` trips) ended 2026-12-03: it reached only arm64's default -O3, where dropping it changed no object (QuickrBasic 126 modules, 235 C programs). IPACP-SHARED is arm64's (row in above-main-rows.md); it also applies on any target under `-fipa-cp-clone` or `-Omax`.

## REC-10 (2026-11-13, x86-m32): the recursive-edge bar is 22 at -O2 too

`Tuning::recursive_edge_growth` was (12, 22): a body past 12 `gcc_insns` was copied at -O3 only. recchop's `chop` is 14 and gcc copies it at -O2 (its dump: size 21, "Performing recursive inlining"), so recchop -O2 was 7183 clk / 167 B against gcc's 5818 / 1239 (+16.6% at the rate). bintree's `walk` is also 14 and gcc leaves it at -O2: no size bar separates the two. Bar (22, 22), A/B on 121 programs against the same tip: 5 -O2 programs change, all faster; no -O3 cell changes.

| program (-O2) | clk | bytes |
|---|---|---|
| recchop | 7183 -> 5397 | 167 -> 608 |
| x_hanoi2 | 219202 -> 160540 | 223 -> 929 |
| quicksort | 219700 -> 202049 | 282 -> 1121 |
| queens | 140249 -> 134585 | 478 -> 931 |
| bintree | 60877 -> 57532 | 290 -> 693 |

Tried and refused: `priced_self_inlining` (m16's price rule) at m32, depth 2..4, ceilings 100..200: fib 19 k -> 358 k clk, rectwo 348 k -> 1.8 M, frames +52%; its saving ignores the pure calls GVN merges across copies. Owner x86-m32, exit 2026-12-10 (gcc's own size count replaces the fit, as REC-2).
