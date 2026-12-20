# M16-STACK-ALIGN: misaligned dword operands left at the tip (card, 2026-12-19)

- Owner: x86-m16 (from w12, 2026-12-18). Review 2027-01-14.
- Landed since the 2026-12-17 card: frame dword slots laid on a dword from the entry phase (#11862, row M16-STACK-PHASE, `stackphase.rs`), BASIC frames on the module entry phase (#11864), BASIC data on a dword (#11870), a dword phase through self-recursion (#11871). The refused POC and its table are superseded.
- Measured at 5de0621039 (bench, c nib bq16 bas, O1-O3 and Os; the later commits touch no m16 frame or data code). Instrument: icount's misaligned dword operands, 3 clocks each in `priced_clocks`. Per site from the same run of icount, whose total equals the bench's (grep bq16 O2: 1,073,704).
- At O1-O3, 290 of 456 cells have no misaligned operand. The earlier stake is gone: rectwo, sfm16_float, nbody, fpbench (c), nbody_single (bas), frames, bintree and grep (nib) are at 0 or 1 at O2, jpeg_single (c) at 211.

Every O1-O3 cell above 0.1% of its priced clocks:

| Cell | Misaligned | Priced clocks | Where | Cause |
|---|---|---|---|---|
| grep bq16 O1 | 2,100,235 | 12.9% | `[bp-16h]`, `[bp-1Ah]` | The kernel's frame is the one the runtime's entry call builds (B$ENRA, 138 to 140 B below BP). The walk finds its phase (2) but leaves the frame as the runtime laid it (`layable`: entry above 0). BP is 0 mod 4 at run time; the hot dwords sit at 2 mod 4. |
| grep bq16 O2, O3 | 1,073,704 | 8.4% | `[bp-72h]`, `[bp-82h]` | Same. |
| jpeg_single nib O1; O2, O3 | 1,622,046; 1,179,678 | 5.1%; 4.2% | `fld dword ptr [bx+di]`, `[di]` | The f32 cosine table (`$constant2`, 256 B) follows the strings in `.data` with no `align 4`: it starts at DGROUP:019B, and every element read crosses a dword. |
| jpeg_fixed nib O1-O3 | 1,179,865 | 3.2% to 3.4% | `mov eax, [bx+di]`, `[di]` | Same: its i32 table at DGROUP:019B. |
| huge bas O2, O3 | 40,615 | 4.6% | `[bp-32h]` | huge.bas is the one bench program of dialect pds71. `basic_module_call_phase` (datalayout.toml) names llrm and qb45 only, so the PDS 7.1 runtime has no phase and the frame keeps its layout. Under qb45's phase the walk lays the slot at `[bp-52]`. |
| stft_fixed, stft_single, grep bas O1-O3 | 11,286 to 198,793 | 0.1% to 0.3% | not traced | |

- -Os: up to 27% of priced clocks (sfm16_dbg c) and 21% (grep bas). Not laid by design: -Os is judged by bytes and a size build keeps its frame (`layable`).
- Next, each its own head measured on its own:
  - Nib constant arrays on a dword: no head (2026-12-19). The pin states `align 2` for a C `float` table on m16, so a dword table is beyond-pin and needs three independent public sites. Probe at ca8f7041a4: every read-only initialised global of at least 16 B, a multiple of 4, raised to 4 in `globals::alignment` (a local switch, `LLRM_PROBE_DWORD_RO`, not in the repo). Bench c nib bq16 bas, O1-O3, off against on: jpeg_single nib -3.7% to -4.3%, jpeg_fixed nib -3.2% to -3.4%, every other cell and all code bytes unchanged. Those two are one DCT table in twin programs. In the linked image the table moves from offset 0x1b5f to 0x1b60. Typing it by element at the pin's `align 2` lands it there too, but only because the string before it ends on an odd byte: no rule. A head needs a third site.
  - The llrm runtime's B$ENRA frame laid on a dword (CX grown by a dword multiple, the header kept): grep bq16, 8.4% to 12.9%. The 2026-12-17 card held this back for want of a program it costs; this is that program.
    No head (2026-12-19): one site. At dbc87ac2adb1, bq16 O1-O3, grep is the only cell whose misaligned operands are above 0.5% of its priced clocks (8.4% to 12.9%). The rest, lru and crc included, have at most 95 operands in a short run. A head needs two more public programs that move.
  - PDS 7.1's module call phase, measured as qb45's was: huge bas, 4.6%. One bench program, so it needs two more public sites.
- DEVIATE OA-2 (m16 keeps allocas without stack alignment) stays as it is until a head exists.
