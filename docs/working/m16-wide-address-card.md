# M16-WIDE-ADDRESS: a 32-bit address in place of index-register juggling

- Owner: x86-m16. Opened 2026-12-18; review 2027-01-14. Design only, no head.
- Shape: BX, SI and DI are all live, so an address made from AX, CX or DX takes an index register that is saved, set, used and restored. The 32-bit form of the non-index register (`[ecx+ecx]`, 67h) needs none of that.
- Sites, counted at bcadb35622 over the `os_bytes` corpus (real-mode `tests/run/c` and the bench's C and BASIC, -Os and -O2), executions at bench size:

| Program family | Form | Per site | Executions | Legal |
|---|---|---|---|---|
| jpeg_fixed, jpeg_single (BASIC) | `lea bx,[ebx+eax-1]` | -6 B, about -2 clk | 45 | always: a 16-bit `lea` destination keeps the low word |
| matmul (BASIC) | `lea ax,[eax+esi+1]` | -4 B, about -2 clk | 64 | always |
| quicksort (BASIC, and its C twin) | `mov si,es:[ecx+ecx]` in the swap: 9 instructions to 4 | -10 B, about -3 clk | 4,643 (about 4.5% of the program) | not proven |

- Per-site bytes and clocks are derived by hand, not built.
- Under the bar: two certain sites, both cold (net about -10 to -20 B over the corpus).
- Exactness: a memory operand through a 32-bit address is correct only where the 32-bit sum equals the 16-bit one, so both upper halves are zero and nothing carries past bit 15. A 16-bit address wraps where the 32-bit one faults. Quicksort's index is a BASIC INTEGER argument whose upper half and range are not known.
- Mechanism, if built: the Profile's `address_forms` and costs decide; the allocator's word-address roles (`regclass.rs`) assign the 32-bit form when BX, SI and DI are taken; `exactaddress.rs` and `upperzero.rs` decide legality.
- Reopen with a range and upper-half fact for BASIC INTEGER array indices, checked by hand on the quicksort swap.
