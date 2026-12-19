# M16-STACK-ALIGN: dword frame slots on a 4-aligned stack, refused by the all-8 bar

- Owner: x86-m16 (from w12, 2026-12-18). Opened 2026-12-17; review 2027-01-14. Head: the phase walk (`stackphase.rs`, row M16-STACK-PHASE); the POC below was built twice and is not landed.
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
- Stake at O2, priced clocks lost to misaligned operands (2026-12-18): rectwo (c) +25.3%, sfm16_float* (c) +21%, nbody_single (bas) +20.3%, nbody (c) +16.0%; fpbench (c) is 6.8% below Open Watcom unpriced and 0.5% priced.
- Where the misaligned operands are (O2, by base): rectwo, fpbench, nbody and sfm16_float all BP-based frame dwords; nbody_single 444,015 BP-based and 180,048 through a pointer; grep (nib) 2,100,463 BP-based; jpeg_fixed (nib) 223,203 BP-based and 1,843,200 through a pointer; jpeg_single (c) 663,552 through a pointer, 24 BP-based, 210 arguments. The stack is in DGROUP, so a frame array reached through a pointer is a DS operand: moving the frame moves 663,576 of jpeg_single's (a 2-byte move leaves 211). No dword `push` or `pop` runs in any of these kernels.
- Cause: dword slots lie at multiples of 4 below BP, as if BP were 0 mod 4; BP is the entry SP less the return address and 2. `main` enters at 0 mod 4, and 12 of the C kernels enter at 0, so their BP is 2 mod 4. In rectwo, fpbench, nbody and sfm16_float every execution of a frame dword is misaligned; in bintree and recchop half are, as the self-recursion moves the phase by 2 a level.
- jpeg_single: no misaligned access leaves (663,787 -> 663,794; the hot frame sites `mov [bp-8],ebx` x 9,216 x 2 are in the parent and the POC alike), so the added pad instructions (+93,742) are all cost.
- Call pad costs at speed, seen in the asm: a padded call turns `push cx; push ax; push bx` into `sub sp,8` and three `mov [bx+n]` stores, and a frameless function gains `push bp; mov bp,sp; sub sp,4 ... leave` only to carry a pad. jpeg_fixed's +2.1M instructions are not separated between these and the argument effect: unproven, not a finding.
- Next, after the phase walk: recursion is padded to one phase (frames -4.2% (c) to -3.7% (bas), recchop -3.5%, bintree -3.0%, recpow -1.3% at O2; 456 cells, 0 worse, 0 code bytes); frames B$ENRA builds stay as the runtime lays them: traced at O2 (bq16, bas) they hold at most 8 misaligned operands in jpeg_fixed, jpeg_single, stft_fixed, stft_single and frames (0.00% of priced clocks; 151 of 153 in a toy built to show them), so the design (CX grown by a dword multiple, the header kept) waits for a program they cost; data-side misalignment (jpeg_single 3.1% (bq16) / 4.6% (bas) of priced clocks, stft_single 2.6% / 2.7%, jpeg_fixed 1.4% / 2.7%) is laid as C lays its data: the constant pool by `constpool::entry`, number arrays typed by element as clang types them so the pin's `getGVAlignment` raises them (186 cells: 39 better, 0 worse; jpeg_single -3.1% / -4.5%); our own call sites calling at a dword, a convention a caller in another module could then rely on, measured on its own.
- The POC's next decision (design, not a patch to the pad): choose the call phase from the callee's dword argument offsets and its frame together (callee first, interprocedural), or load a dword argument at an odd-word offset as two words.
- DEVIATE OA-2 (m16 keeps allocas without stack alignment) stays as it is until a head exists; its reword to -Os only rides on that head.
