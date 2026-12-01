//! C16 took a split edge before the other blocks at m16 too: the object of
//! `known_loads_walks.c` was 54 B larger at -Os (3065 B against 3011) and 41 B
//! at -O1 (3121 against 3080) than in the pin's order.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn the_m16_object_of_known_loads_walks_is_in_the_pins_block_order() {
    if tools::require("LLRM_PIN_CLANG").is_none() || !tools::ow() {
        return;
    }
    let dir = scratch::dir("m16splitedges");
    for (level, limit) in [("-Os", 3011), ("-O1", 3080)] {
        let object = dir.join("k.obj");
        let run = tools::cc("x86_16-wat")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c/known_loads_walks.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let size = std::fs::metadata(&object).unwrap().len();
        assert!(size <= limit, "{level}: {size} B, a split edge was joined first");
    }
}
