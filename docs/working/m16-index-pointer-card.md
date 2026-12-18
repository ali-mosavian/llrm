# M16-INDEX-POINTER: a loop's four indices on three index registers

- Owner: x86-m16. Opened 2026-12-18; review 2027-01-14. Design only, no head.
- Repro: `bench/stft_fixed/stft_fixed.c`, the butterfly (`for (j = 0; j < half; ++j)`), `x86_16-dos -O2 -march=i486`. Counted at bcadb35622 (per-address emulator counts, bench size): 64,512 trips, 19 frame loads and stores a trip, 1.23M of the program's 1.43M frame operations; the program is 16.95M priced clocks.
- Cause, read in the assembly:
  - Four index values live through the loop: `i*4`, `(i+half)*4`, `j*4` and the twiddle offset. Real mode indexes through BX, SI and DI only, so one of them is saved and reloaded each trip.
  - Dword data is given ESI and EDI while SI and DI index, so the index in them is saved around each such use.
- The pin's shape (our m32 output, the same loop): two bases and `j*4` (`edi+eax`, `ebp+eax`), the twiddle offset kept in a stack slot; with seven registers it makes 9 frame operations a trip.
- Target, derived by hand (not built): one pointer `p = (i+j)*4` in SI, `half*4` in BX (`re[i+j+half]` is `[bx+si]`), the twiddle offset in DI, the data in EAX, ECX and EDX: about 4 frame operations a trip, no address-size prefix. About 15 operations a trip fewer, roughly 1M clocks, 6% of the program: an estimate, not a measurement.
- Not this card: 32-bit address forms (`[eax+...]`, 67h). They leave the same six registers and add a clock per prefixed access (about 10 a trip here).
- Next decision: whether loop strength reduction forms one pointer for `i+j` where the target has fewer index registers than the pin's shape needs, and whether the allocator keeps dword data out of SI and DI while they index.
