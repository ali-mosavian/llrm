# M16-FAR-WINNER: far arrays at one index keep a scaled index past the LSR complexity limit

- Owner: x86-m16. Opened 2026-12-17; review 2027-01-14.
- Repro: six far arrays read and written at one index, `FOR i = -n TO n` (`tests/inputs/qb/particle.bas` ADVANCE), `x86_16-dos -O2`. The loop makes `lea bx,[ecx+ecx]` and keeps `inc dx; cmp cx,ax; mov cx,dx; jne` every trip. With two arrays LSR shares one offset: `add bx,2; dec ax; jne`.
- Cause: past the complexity limit, `NarrowSearchSpaceByPickingWinnerRegs` keeps the register most uses name. That is the invariant `-2*n` (7 uses), not the shared offset `{100-2n,+,2}` (6): the exit use has no stride-2 formula, as scaling the compare needs a no-wrap fact the frontend does not give. The pointer recurrences left lose to the loop as written.
- Tried, not landed:
  - The pin's `-lsr-exp-narrow`: os_bytes +228 B (jpeg bas +112 B twice, particle bas +16 B).
  - A vote by the uses that hold a register (no vote for an invariant, none at a scale `Tti::scale_folds` refuses). Particle bas -O2 clocks 304,617 -> 274,515; particle c 166,870 -> 166,663. But nbody c -O2 instructions 48,659 -> 66,459 and +75 B (frame spills); nbody bas -Os +12 B; the seven-term loop of `test_hir_part3` steps its offset in the frame. Gating it on LU3b's registers left keeps the nbody c loss.
- Why it fails: the vote trades work per trip for registers, and the rating does not see the spills (LU3b's exit).
- Reopen when LSR's rating prices the spills, or with a vote that adds no register.
