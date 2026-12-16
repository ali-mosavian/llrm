//! m16 -Os spills that remake a value from its definition.
//!
//! `reMaterializeAll` walks the register and its snippets. Ours skipped the
//! snippets: a piece copied from a spilled argument was remade as a register
//! load, `mov ax, [bp+6]; movzx si, al`, not folded into its one use,
//! `movzx si, byte ptr [bp+6]` (file.c's B$OPEN, +2 B). And a register whose
//! readers were all remade kept a frame cell no instruction reads: gfxdev.c's
//! `_gd_run` had `enter 54, 0` for a deepest cell at `[bp-50]`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// `source`, a file of the real-mode BASIC runtime, as its build compiles it.
fn runtime_listing(source: &str) -> String {
    let runtime = tools::root().join("runtime/qb");
    let dir = scratch::dir("m16remat");
    let out = dir.join("out.s");
    let mut cc = tools::cc("x86_16-wat");
    cc.env("LLRM_LLC", tools::llc()).args(["-Os", "-S", "-mabi=regparm3", "-mbss-begin"]);
    for include in ["", "dos/m16", "dev", "dev/dos/m16", "dev/dos"] {
        cc.arg("-I").arg(runtime.join(include));
    }
    let run = cc.arg(runtime.join(source)).arg("-o").arg(&out).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn for_size_a_spilled_argument_is_extended_from_its_cell() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let listing = runtime_listing("file.c");
    let lines: Vec<&str> = listing.lines().map(str::trim).collect();
    for pair in lines.windows(2) {
        let Some((register, _)) = pair[0].strip_prefix("mov ").and_then(|rest| rest.split_once(", word ptr [bp+"))
        else {
            continue;
        };
        let low = format!(", {}l", &register[..1]);
        assert!(
            !((pair[1].starts_with("movzx ") || pair[1].starts_with("movsx ")) && pair[1].ends_with(&low)),
            "an argument loaded to be extended: {pair:?}\n{listing}"
        );
    }
}

#[test]
fn for_size_a_frame_ends_at_its_deepest_cell() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let listing = runtime_listing("dev/dos/gfxdev.c");
    let mut function = "";
    let mut frame: Option<u32> = None;
    let mut deepest = 0;
    let check = |function: &str, frame: Option<u32>, deepest: u32| {
        if let Some(frame) = frame {
            assert_eq!(
                frame, deepest,
                "{function}: a frame of {frame} bytes, its deepest cell at [bp-{deepest}]\n{listing}"
            );
        }
    };
    for line in listing.lines().map(str::trim) {
        if let Some(name) = line.strip_suffix(" proc far").or_else(|| line.strip_suffix(" proc near")) {
            check(function, frame, deepest);
            (function, frame, deepest) = (name, None, 0);
        }
        if let Some(size) = line.strip_prefix("enter ").and_then(|rest| rest.strip_suffix(", 0")) {
            frame = size.parse().ok();
        }
        for cell in line.split("[bp").skip(1) {
            if let Some(offset) = cell
                .split(']')
                .next()
                .and_then(|inside| inside.rsplit_once('-'))
                .and_then(|(_, n)| n.parse::<u32>().ok())
            {
                deepest = deepest.max(offset);
            }
        }
    }
    check(function, frame, deepest);
}
