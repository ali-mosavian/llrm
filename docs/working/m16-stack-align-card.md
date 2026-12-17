# M16-STACK-ALIGN: dword frame slots on a 4-aligned stack, refused by the all-8 bar

- Owner: w12. Opened 2026-12-17. Design only; review 2027-01-14. No head: the POC was built twice and is not landed.
- Cost it targets: m16 charges 3 clocks per dword operand across a 4-byte boundary (priced clocks). The entry `sp` is 0 mod 4 in all 15 C programs and in nib's grep, mandel and stft_fixed; a nib program whose stack segment is 2 mod 4 (frames: 4634) starts misaligned, so the segment size needs rounding to 4.
- POC (one speed-level decision `keeps_stack_dword_aligned`; the return address counted as it is, 4 B for a far callee; frame slots laid from the aligned call; far functions padded too; allocas biased alike; nib stack rounded to 4), priced clocks against the parent at O1-O3:

| Program | Parent -> POC | Misaligned |
|---|---|---|
| bintree (c) | -3.0% | 900 -> 0 |
| rectwo (c) | -20.2% | 194,479 -> 0 |
| recchop (c) | -3.4% | 124 -> 0 |
| mandel (c) | -3.2% | 8,897 -> 0 |
| frames (nib) | -3.6% O1, -4.8% O2/O3 | 122,738 / 162,341 -> 0 |
| grep (nib) | O2/O3 -12.2%, O1 +0.003% | 2,100,465 -> 1,026 (O1 237 -> 1,026) |
| jpeg_single (c) | +0.2% O1/O2, +0.0% O3 | 663,787 -> 663,794 |
| jpeg_fixed (nib) | +0.9% O1, +1.5% O2, +3.4% O3 | 2.07M -> 1.18M (O2) |

- Refused: the bar is every program equal or better at O1, O2 and O3.
- grep O1: its 1,025 misaligned accesses are one site, `lds dx,[bp+8]`, a far-pointer argument at offset 2 behind a word. The callee reads it at `S_c + 2`; with `S_c` = 0 mod 4 it sits at 2 mod 4. The parent had `S_c` = 2 mod 4 by luck. The model 1,025 x 3 priced - 1,020 `pad_nops` = +1,347 reproduces the counted +1,347.
- jpeg_single: no misaligned access leaves (663,787 -> 663,794; the hot frame sites `mov [bp-8],ebx` x 9,216 x 2 are in the parent and the POC alike), so the added pad instructions (+93,742) are all cost.
- Call pad costs at speed, seen in the asm: a padded call turns `push cx; push ax; push bx` into `sub sp,8` and three `mov [bx+n]` stores, and a frameless function gains `push bp; mov bp,sp; sub sp,4 ... leave` only to carry a pad. jpeg_fixed's +2.1M instructions are not separated between these and the argument effect: unproven, not a finding.
- Next decision (design, not a patch to the pad): choose the call phase from the callee's dword argument offsets and its frame together (callee first, interprocedural), or load a dword argument at an odd-word offset as two words.
- DEVIATE OA-2 (m16 keeps allocas without stack alignment) stays as it is until a head exists; its reword to -Os only rides on that head.
