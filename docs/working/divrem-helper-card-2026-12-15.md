# DIVREM-HELPER: an i64 remainder from the divide routine (m32)

- Id: `DIVREM-HELPER`, `legalize_types.rs`. Owner: m64b. Opened 2026-12-15. Decide by 2026-12-27.
- Why no measure: #7614 (2026-11-07) predicted about -50k clk on `x_ll_div` (ours 87.4k clk of mul/imul, gcc 36.6k) and never measured it.
- Measure to take: `x_ll_div` m32 -O2 clocks with the helper on and off, plus the m32 -Os bytes of the QB modules that divide an i64.
- Decision: renew with the number and date if the helper wins; else retire it.
- Decided 2026-12-29: kept. Without the helper, m32 DOS x_ll_div runs +77.5% clocks (-Os +93.7%) and x_int64_division +28 to +29%, +148 to +175 B over both; no program is better. A hosted object calls libgcc and does not change.
