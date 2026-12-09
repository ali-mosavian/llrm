//! Two pinned-copy modes that coalesce a function alike allocate it alike:
//! the second takes the first's result instead of running greedy again.
//! `data/decide_memo/*.s` is the assembly of the compiler before the memo.

use llrm_z80::compile::module_priced;
use llrm_z80::driver::{Level, Request};

const IR: &str = include_str!("data/extension_chain_fused_o2.ll");

#[test]
fn a_mode_that_coalesces_alike_takes_the_allocation_of_the_one_before() {
    llrm_spike_mf::tolir::take_decide_hits();
    for level in [Level::O2, Level::Os] {
        module_priced(IR, &Request::new(level)).expect("compiles");
    }
    let hits = llrm_spike_mf::tolir::take_decide_hits();
    assert!(hits > 0, "no allocation was taken from the one before: every mode ran greedy again");
}

#[test]
fn the_assembly_is_the_one_made_before_allocations_were_taken() {
    let input = std::env::temp_dir().join(format!("decide_memo_{}.ll", std::process::id()));
    std::fs::write(&input, IR).unwrap();
    let golden = [
        ("-O1", include_str!("data/decide_memo/1.s")),
        ("-O2", include_str!("data/decide_memo/2.s")),
        ("-O3", include_str!("data/decide_memo/3.s")),
        ("-Os", include_str!("data/decide_memo/s.s")),
        ("-Oz", include_str!("data/decide_memo/z.s")),
    ];
    for (level, want) in golden {
        let out = std::env::temp_dir().join(format!("decide_memo_{}_{}.s", &level[1..], std::process::id()));
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-z80-llc"))
            .args(["-S", level, "-o"])
            .arg(&out)
            .arg(&input)
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(std::fs::read_to_string(&out).unwrap(), want, "{level}: the assembly differs");
        let _ = std::fs::remove_file(out);
    }
}
