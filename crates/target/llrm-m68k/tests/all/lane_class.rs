//! QuickrBasic's `pscr_scroll` reads a halfword cell through byte lanes of its
//! row and column values. The pin's `recomputeRegClass` keeps a register only
//! if the lane its reader names is one the reader allows
//! (`getMatchingSuperRegClass`); without that, a split value took a register
//! with no lane for the byte reader and `llrm-m68k-llc` refused the function
//! (`no register for a lane of value N`) at 68000 -O1, -O2 and -Os.

use llrm_m68k::driver::{Level, assembly, cpu_of};

#[test]
fn a_value_read_through_a_byte_lane_takes_a_register_that_has_one() {
    let source = include_str!("../data/pscr_scroll_lanes.ll");
    for cpu in ["68000", "68020"] {
        assembly(source, cpu_of(cpu).unwrap(), Level::O1).unwrap_or_else(|why| panic!("{cpu} -O1: {why}"));
    }
}
