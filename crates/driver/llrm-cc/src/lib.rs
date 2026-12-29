//! `llrm-cc`: a cc-compatible driver that runs the pinned, unmodified clang for
//! the front end (`-S -emit-llvm -Xclang -disable-llvm-passes`) and `llrm-llc`
//! for the rest. Only phase flags are understood; every other flag goes to
//! clang. Preprocess, dependency and query jobs run clang as is.

mod inline_asm;
mod lifetimes;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// The facts of a data layout that decide a struct's shape and a call's frame:
/// endianness, and each type's size and ABI alignment, with LLVM's defaults for
/// what the string leaves out. Preferred alignments, stack alignment, mangling,
/// integer widths past 64 and the address spaces clang adds (above 255) change
/// no layout.
pub fn layout_facts(datalayout: &str) -> BTreeMap<String, String> {
    let mut facts: BTreeMap<String, String> = [
        ("e", "big"),
        ("p", "64:64"),
        ("i8", "8"),
        ("i16", "16"),
        ("i32", "32"),
        ("i64", "32"),
        ("f32", "32"),
        ("f64", "64"),
        ("f80", "128"),
    ]
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .into();
    for spec in datalayout.split('-') {
        let parts: Vec<&str> = spec.split(':').collect();
        let key = parts[0];
        match key {
            "e" => {
                facts.insert("e".into(), "little".into());
            }
            _ if key.starts_with('p') => {
                let space = key[1..].parse::<u32>().unwrap_or(0);
                if space < 256 && parts.len() > 2 {
                    facts
                        .insert(if space == 0 { "p".into() } else { key.into() }, format!("{}:{}", parts[1], parts[2]));
                }
            }
            _ if facts.contains_key(key) && parts.len() > 1 => {
                facts.insert(key.into(), parts[1].into());
            }
            _ => {}
        }
    }
    facts
}

/// The sizes in bytes the C front end lays types out as (`[c]` of the
/// description).
#[derive(Clone, Debug, PartialEq)]
pub struct CAbi {
    pub int: u32,
    pub long: u32,
    pub long_long: u32,
    pub pointer: u32,
    pub function_pointer: u32,
    pub size_t: u32,
    pub ptrdiff_t: u32,
    pub wchar_t: u32,
    pub double: u32,
    pub long_double: u32,
    pub enumeration: u32,
}

/// Per-target facts; the file's header says what each field is.
#[derive(Clone, Debug, Deserialize)]
pub struct Target {
    pub triple: String,
    /// The crate whose description (`crates/target/llrm-NAME`) states the C
    /// sizes; `wchar_bytes` and `long_double_bytes` are this row's libc's
    /// departures from it.
    #[serde(default)]
    pub description: Option<String>,
    /// The file of `description`'s `src/machines` that states the layout and
    /// the C sizes, where it is not `datalayout.toml` (wasm's has a file per
    /// pointer width).
    #[serde(default)]
    pub description_file: Option<String>,
    #[serde(default)]
    pub wchar_bytes: Option<u32>,
    #[serde(default)]
    pub long_double_bytes: Option<u32>,
    /// `description`'s sizes with the row's departures applied (filled by
    /// `targets`).
    #[serde(skip)]
    pub c_abi: Option<CAbi>,
    /// What llrm-llc is told the module's layout is (its target's
    /// `datalayout.toml`).
    pub datalayout: String,
    /// What clang prints for the triple where it differs from `datalayout`,
    /// which replaces it; absent, `datalayout`.
    pub clang_datalayout: Option<String>,
    pub clang: Vec<String>,
    pub llc: Vec<String>,
    /// The backend program beside this driver; `llrm-llc` unless the target has
    /// its own.
    #[serde(default = "default_llc")]
    pub llc_program: String,
    /// An environment variable naming a clang for this target (a patched
    /// build), ahead of the pinned one.
    pub clang_env: Option<String>,
    /// Whether the backend takes `-O<n>`.
    #[serde(default = "yes")]
    pub llc_level: bool,
    /// Why the backend takes no `-O<n>`; required where `llc_level` is false.
    pub llc_level_reason: Option<String>,
    /// Whether the backend takes the `-f[no-]PASS` switches (`BACKEND_PASSES`,
    /// `-f[no-]unroll-loops`). Where it does not, the driver leaves them out
    /// and says so: the pin's clang writes `noinline` and the loop hints into
    /// the IR, and the backend reads them there.
    #[serde(default = "yes")]
    pub llc_passes: bool,
    /// Why the backend takes no pass switch; required where `llc_passes` is
    /// false.
    pub llc_passes_reason: Option<String>,
    /// Whether the backend takes `-f[no-]function-sections` and
    /// `-f[no-]data-sections`. Where it does not, the driver leaves them out
    /// and says so: the program is the same, with what nothing uses kept.
    #[serde(default)]
    pub llc_sections: bool,
    /// Whether the backend takes `-mcmodel=` (the pin's `llc -code-model`) and
    /// clang does not: the driver gives the flag to the backend alone.
    #[serde(default)]
    pub llc_mcmodel: bool,
    /// The backend takes `-relocation-model=` (as the pin's llc does): the
    /// driver states what clang's flags chose, since clang's IR carries it
    /// only as a module flag it may leave out.
    #[serde(default)]
    pub llc_reloc: bool,
    /// DEVIATE UNROLL-O1 (owner x86-m32, exit 2027-03-12): `-funroll-loops` is
    /// the default at `-O1`. clang's `UnrollLoops` is off there, so it marks
    /// every loop `llvm.loop.unroll.disable` (CGLoopInfo.cpp#L820) and the
    /// pin's -O1 never unrolls; gcc does (x_life O1: 64k taken `jne` against
    /// gcc's 16k). Measured 2026-11-30, m32 -O1, 30 bench cells: ours is -4.1%
    /// clocks geomean against `-fno-unroll-loops` (8 cells faster, 1 slower:
    /// nbody_fixed +0.5%; matmul -38%, crc -27%), +4396 B.
    #[serde(default)]
    pub unroll_at_o1: bool,
    /// DEVIATE OMIT-FP (owner arm64, exit 2027-03-13): `-fomit-frame-pointer`
    /// is the default above -O0, as gcc's is from -O1. The pin's clang drops
    /// the frame pointer when optimizing on Linux x86, arm and systemz and on
    /// riscv, ppc, mips and m68k, but not on aarch64 Linux
    /// (`CommonArgs.cpp:143`, `default: return true`): every non-leaf function
    /// there builds an x29 frame. Over QuickrBasic -Os: -30,152 B of 532,651,
    /// 135 objects smaller, none larger.
    #[serde(default)]
    pub omit_frame_pointer_when_optimizing: bool,
    /// DEVIATE DIRECT-EXTERN-PIE (owner anyisa, review 2027-01-31): clang's
    /// `-fdirect-access-external-data` is the default under `-fPIE` (an
    /// executable), never `-fPIC`. The pin's clang reads an external variable
    /// through the GOT; gcc and the linker's copy relocation read it with one
    /// `mov eax, [rip + sym]`.
    #[serde(default)]
    pub direct_extern_at_pie: bool,
    /// DEVIATE JUMPTHREAD-O1 (owner arm64, exit 2027-03-31; m68k shares it):
    /// `-fthread-jumps` is the default at `-O1`. The pin's -O1 pipeline has no
    /// `JumpThreadingPass` (PassBuilderPipelines.cpp#L495), so clang's IR keeps
    /// a branch on a value its predecessor set. Row JUMPTHREAD-O1.
    ///
    /// m68k (owner m68k, exit 2027-01-31): without it (2026-12-08) -O1 is
    /// 4.9%/5.7% slower geomean on the programs that change, QuickrBasic
    /// +5.2 KB (68000/68020).
    ///
    /// arm64 (owner arm64, exit 2027-03-31): without it (2026-12-29)
    /// QuickrBasic -O1 runs 14.6% more instructions (geomean) and is 10,395 B
    /// larger.
    ///
    /// The x86 and 6502 rows take it too: m32 (owner x87, exit 2026-11-27),
    /// m64 (owner x86-m64, exit 2026-11-24), 6502 (owner 6502, exit
    /// 2026-11-24); QuickrBasic -O1 instructions are 1.15x (m32) and 1.20x
    /// (m64) without it.
    #[serde(default)]
    pub thread_jumps_at_o1: bool,
    /// DEVIATE SPEED-O1 (owner x86-m32, exit 2027-03-13; measured #9860
    /// 2026-11-14: m32 -O1 counted cells 82 -> 104 of 121, net -9.7M clk, +21
    /// KB; re-measure by 2027-01-14; user ruling 2026-11-14: -O1 to -O3
    /// match the best compiler by clocks): `-fllrm-speed-rate` is the
    /// default at `-O1`, so the target's byte price at speed counts there
    /// as at -O2. The pin's -O1 gates every metric alone. Measured
    /// 2026-11-30, m32 -O1, 30 bench cells: ours is -5.4% clocks geomean
    /// against `-fno-llrm-speed-rate` (15 cells faster, 3 slower: fib
    /// +3.2%; matmul -39%, quicksort -11%), +4714 B; QB +30217 B.
    #[serde(default)]
    pub speed_rate_at_o1: bool,
    /// DEVIATE PRE-O1 (owner x86-m16, exit 2027-03-31; user ruling
    /// 2026-11-14: -O1 to -O3 match the best compiler by clocks): `-ftree-pre`
    /// is the default at `-O1`, so GVN makes a partial redundancy full there as
    /// at -O2. The pin's -O1 GVN does not (`GVNOptions` default, PRE off).
    ///
    /// Measured 2026-12-24 (657263c9c5, m16 C/Nib/BASIC at -O1, 152 cells): the
    /// pin's rule is +0.52% geomean clocks and +643 B; 19 cells slower
    /// (rectwo +40%, bintree +23%, fib +19%), 6 faster (stft_fixed~bounds
    /// -36%, lru -7%, recfloat -6%).
    #[serde(default)]
    pub pre_at_o1: bool,
    /// DEVIATE REC-O1 (owner x86-m32, exit 2027-03-13; measured #10101
    /// 2026-11-16: m32 -O1 bintree 995 -> 300 B, fib 205 -> 66 B; re-measure by
    /// 2027-01-14): `-fno-inline-recursive` is the default at `-O1`. gcc's
    /// recursive inlining is `-finline-small-functions` (-O2 and up), and
    /// neither bar compiler makes copies of a recursion at -O1; SPEED-O1
    /// turned them on as a side effect (bintree -O1 995 B against 292 B, no
    /// counted clock gained). Measured 2026-11-30: without it bintree is
    /// 1433 B against 557, fib 708 B against 199 (the pin's clang -O1 makes
    /// none: 199 B).
    #[serde(default)]
    pub no_recursion_at_o1: bool,
    /// `-fwhole-program` is the default where the driver links one C source
    /// into an executable: nothing else names its globals, so what `main`
    /// does not reach is not in the program (LLVM's `InternalizePass` with
    /// `GlobalDCE`; llvm-mos's `--gc-sections` does the same).
    #[serde(default)]
    pub whole_program: bool,
    pub object: String,
    pub link: Vec<String>,
    /// The command that runs an executable of the target, the executable last;
    /// absent where the host runs it.
    #[serde(default)]
    pub run: Vec<String>,
}

fn default_llc() -> String {
    "llrm-llc".into()
}

fn yes() -> bool {
    true
}

const TARGETS: &str = include_str!("../targets.toml");
/// The clang commit llrm's passes were translated from; the one place it is
/// written for this driver.
const PIN_FILE: &str = include_str!("../../../../toolchain/clang/pin");

/// The pin file's first line. The lines after it are builds of the pin that
/// carry patches, and report their own commit.
fn pin() -> &'static str {
    PIN_FILE.lines().next().unwrap_or_default().trim()
}
const OW_COMMIT_FILE: &str = include_str!("../../../../toolchain/owshim/ow-commit");
const OW_RECIPE_FILE: &str = include_str!("../../../../toolchain/ow-clib-recipe");

/// The Open Watcom tree `{ow}` names: `llrm/ow-src-<commit>-<recipe>` under the
/// cache directory `cache`: the commit toolchain/owshim/ow-commit pins, the
/// build scripts' hash toolchain/ow-clib-recipe holds.
/// tools/ow-fetch.sh makes it; llrm-cc never does.
pub fn ow_tree_in(cache: &Path) -> PathBuf {
    cache.join("llrm").join(format!("ow-src-{}-{}", OW_COMMIT_FILE.trim(), OW_RECIPE_FILE.trim()))
}

/// The Open Watcom tree on this machine (`ow_tree_in` of the cache directory).
pub fn ow_tree() -> PathBuf {
    ow_tree_in(&cache_dir())
}

/// Whether the tree under `cache` is whole: toolchain/cache.sh writes
/// `.complete` last, so a directory without it is an interrupted or running
/// fetch.
pub fn ow_present_in(cache: &Path) -> bool {
    ow_tree_in(cache).join(".complete").is_file()
}

/// `ow_present_in` the cache directory of this machine.
pub fn ow_present() -> bool {
    ow_present_in(&cache_dir())
}

/// `$XDG_CACHE_HOME`, else `~/.cache`: where toolchain/owclib.sh puts the tree.
fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache"))
}

/// `word` with `{ow}` replaced by the tree under `cache` where it is whole;
/// where it does not the word stays, and `missing_ow` says so.
fn with_ow(
    word: &str,
    cache: &Path,
) -> String {
    let tree = ow_tree_in(cache);
    if word.contains("{ow}") && ow_present_in(cache) {
        word.replace("{ow}", &tree.display().to_string())
    } else {
        word.to_owned()
    }
}

fn missing_ow(cache: &Path) -> String {
    format!(
        "llrm-cc: the Open Watcom tree {} is missing: run tools/ow-fetch.sh to make it",
        ow_tree_in(cache).display()
    )
}

/// The llrm checkout this driver was built in, for the tools the recipes name.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
const DEFAULT_TARGET: &str = "x86_64-linux";

/// `text` with each `{datalayout:NAME}` replaced by the `datalayout` of
/// crates/target/llrm-NAME's description.
fn expanded(text: &str) -> Result<String, String> {
    let mut out = text.to_owned();
    while let Some(start) = out.find("{datalayout:") {
        let end = start + out[start..].find('}').ok_or("targets.toml: unclosed {datalayout:")?;
        let name = &out[start + "{datalayout:".len()..end];
        let path = format!("{ROOT}/crates/target/llrm-{name}/src/machines/datalayout.toml");
        let description = description_text(name, None, &path)?;
        let table: toml::Table = description.parse().map_err(|error| format!("{path}: {error}"))?;
        let layout = table.get("datalayout").and_then(toml::Value::as_str).ok_or(format!("{path}: no datalayout"))?;
        out.replace_range(start..=end, layout);
    }
    Ok(out)
}

/// The description files targets.toml names, embedded: a dist read them from
/// the checkout it was built in, so deleting or moving that checkout failed
/// every compile ("No such file", 2345 of 3911 A/B cells void on 2026-11-07).
const DESCRIPTIONS: &[(&str, &str, &str)] = &[
    ("6502", "datalayout.toml", include_str!("../../../target/llrm-6502/src/machines/datalayout.toml")),
    ("arm64", "datalayout.toml", include_str!("../../../target/llrm-arm64/src/machines/datalayout.toml")),
    ("arm64", "datalayout-darwin.toml", include_str!("../../../target/llrm-arm64/src/machines/datalayout-darwin.toml")),
    ("m68k", "datalayout.toml", include_str!("../../../target/llrm-m68k/src/machines/datalayout.toml")),
    ("wasm", "datalayout32.toml", include_str!("../../../target/llrm-wasm/src/machines/datalayout32.toml")),
    ("wasm", "datalayout64.toml", include_str!("../../../target/llrm-wasm/src/machines/datalayout64.toml")),
    ("x86-m16", "datalayout.toml", include_str!("../../../target/llrm-x86-m16/src/machines/datalayout.toml")),
    ("x86-m32", "datalayout.toml", include_str!("../../../target/llrm-x86-m32/src/machines/datalayout.toml")),
    ("x86-m64", "datalayout.toml", include_str!("../../../target/llrm-x86-m64/src/machines/datalayout.toml")),
    ("z80", "datalayout.toml", include_str!("../../../target/llrm-z80/src/machines/datalayout.toml")),
];

/// The text of crate `llrm-NAME`'s description `file` (default
/// `datalayout.toml`): the embedded copy, else `path` on disk.
fn description_text(
    name: &str,
    file: Option<&str>,
    path: &str,
) -> Result<String, String> {
    let file = file.unwrap_or("datalayout.toml");
    match DESCRIPTIONS.iter().find(|(crate_name, one, _)| *crate_name == name && *one == file) {
        Some((_, _, text)) => Ok((*text).to_owned()),
        None => std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}")),
    }
}

include!(concat!(env!("OUT_DIR"), "/toolchain.rs"));

/// toolchain/clang as the recipes' `{root}/toolchain/clang`: the checkout's own
/// where it still exists, else the embedded copy written once under the temp
/// directory (named by its contents, so a changed header makes a new
/// directory).
fn toolchain_dir() -> String {
    let own = format!("{ROOT}/toolchain/clang");
    if std::path::Path::new(&own).is_dir() {
        return own;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for (name, bytes) in TOOLCHAIN_FILES {
        for byte in name.bytes().chain(bytes.iter().copied()) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    let dir = std::env::temp_dir().join(format!("llrm-cc-toolchain-{hash:016x}"));
    if !dir.join(".done").exists() {
        for (name, bytes) in TOOLCHAIN_FILES {
            let path = dir.join(name);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            // written beside and renamed: two drivers starting together never
            // read a half-written header
            let part = path.with_extension(format!("part{}", std::process::id()));
            if std::fs::write(&part, bytes).is_ok() {
                let _ = std::fs::rename(&part, &path);
            }
        }
        let _ = std::fs::write(dir.join(".done"), "");
    }
    dir.display().to_string()
}

/// `word` with `{root}/toolchain/clang` and `{root}` replaced.
fn with_root(word: &str) -> String {
    let word = if word.contains("{root}/toolchain/clang") {
        word.replace("{root}/toolchain/clang", &toolchain_dir())
    } else {
        word.to_owned()
    };
    word.replace("{root}", ROOT)
}

/// The description file of crate `llrm-NAME`: `file`, else `datalayout.toml`.
fn description_path(
    name: &str,
    file: Option<&str>,
) -> String {
    format!("{ROOT}/crates/target/llrm-{name}/src/machines/{}", file.unwrap_or("datalayout.toml"))
}

fn description_of(target: &Target) -> Result<Option<(String, toml::Table)>, String> {
    let Some(name) = &target.description else { return Ok(None) };
    let path = description_path(name, target.description_file.as_deref());
    let text = description_text(name, target.description_file.as_deref(), &path)?;
    let table = text.parse().map_err(|error| format!("{path}: {error}"))?;
    Ok(Some((path, table)))
}

/// The description's `predefines` as clang's `-D` words.
fn predefine_flags(target: &Target) -> Result<Vec<String>, String> {
    let Some((path, table)) = description_of(target)? else { return Ok(Vec::new()) };
    let Some(predefines) = table.get("predefines") else { return Ok(Vec::new()) };
    let words = predefines.as_array().ok_or(format!("{path}: predefines is not a list"))?;
    words
        .iter()
        .map(|word| word.as_str().map(|word| format!("-D{word}")).ok_or(format!("{path}: a predefine is not a string")))
        .collect()
}

fn c_abi_of(target: &Target) -> Result<Option<CAbi>, String> {
    let Some((path, table)) = description_of(target)? else { return Ok(None) };
    let c = table.get("c").and_then(toml::Value::as_table).ok_or(format!("{path}: no [c]"))?;
    let size = |key: &str| -> Result<u32, String> {
        c.get(key)
            .and_then(toml::Value::as_integer)
            .and_then(|bytes| u32::try_from(bytes).ok())
            .ok_or(format!("{path}: [c] has no byte count `{key}`"))
    };
    let mut sizes = CAbi {
        int: size("int")?,
        long: size("long")?,
        long_long: size("long_long")?,
        pointer: size("pointer")?,
        function_pointer: size("function_pointer")?,
        size_t: size("size_t")?,
        ptrdiff_t: size("ptrdiff_t")?,
        wchar_t: size("wchar_t")?,
        double: size("double")?,
        long_double: size("long_double")?,
        enumeration: size("enum")?,
    };
    sizes.wchar_t = target.wchar_bytes.unwrap_or(sizes.wchar_t);
    sizes.long_double = target.long_double_bytes.unwrap_or(sizes.long_double);
    Ok(Some(sizes))
}

/// The inline-assembly facts of the target crate `description` names.
pub fn inline_asm_facts(description: &str) -> Option<llrm_target::inline_asm::InlineAsm> {
    let arm64: std::rc::Rc<dyn llrm_target::Target> = std::rc::Rc::new(llrm_arm64::description::Arm64);
    llrm_driver::all().into_iter().chain([arm64]).find(|one| one.name() == description)?.inline_asm()
}

pub fn targets(text: &str) -> Result<BTreeMap<String, Target>, String> {
    let mut table: BTreeMap<String, Target> = toml::from_str(text).map_err(|error| format!("targets.toml: {error}"))?;
    for target in table.values_mut() {
        finished(target)?;
    }
    Ok(table)
}

/// `target` with its `{datalayout:..}` filled in, its C ABI and its flags
/// resolved.
fn finished(target: &mut Target) -> Result<(), String> {
    target.datalayout = expanded(&target.datalayout)?;
    target.c_abi = c_abi_of(target)?;
    target.clang.extend(predefine_flags(target)?);
    target.clang_datalayout = target.clang_datalayout.take().map(|one| expanded(&one)).transpose()?;
    for word in target.clang.iter_mut().chain(&mut target.llc) {
        *word = with_root(word);
    }
    for word in target.clang.iter_mut().chain(&mut target.llc).chain(&mut target.link) {
        *word = with_ow(&with_environment(word), &cache_dir());
    }
    Ok(())
}

/// The table [`targets`] gives, holding only the row `wanted` names (by name
/// or by triple): a compile reads one row, and parsing and resolving all of
/// them cost 10 M instructions, a third of an empty file's compile. Where the
/// text has no such row, or a shape the split does not read, the whole table
/// is made.
pub fn targets_for(
    text: &str,
    wanted: &str,
) -> Result<BTreeMap<String, Target>, String> {
    let mut rows: Vec<(&str, &str)> = Vec::new();
    let mut at = 0;
    let mut open: Option<(&str, usize)> = None;
    for line in text.split_inclusive('\n') {
        let header = line.trim_end().strip_prefix('[').and_then(|rest| rest.strip_suffix(']'));
        if let Some(name) = header.filter(|name| !name.contains(['[', ']', '.', '"', '\''])) {
            if let Some((was, from)) = open.replace((name, at + line.len())) {
                rows.push((was, &text[from..at]));
            }
        } else if open.is_none() && !line.trim().is_empty() && !line.trim_start().starts_with('#') {
            return targets(text);
        } else if line.trim_start().starts_with('[') {
            return targets(text);
        }
        at += line.len();
    }
    if let Some((was, from)) = open {
        rows.push((was, &text[from..]));
    }
    let by_triple = format!("triple = \"{wanted}\"");
    let row = rows
        .iter()
        .find(|(name, _)| *name == wanted)
        // As `target_named` has it: of rows sharing a triple, the first by
        // name.
        .or_else(|| {
            rows.iter().filter(|(_, body)| body.lines().any(|line| line.trim() == by_triple)).min_by_key(|row| row.0)
        });
    let Some(&(name, body)) = row else { return targets(text) };
    let mut target: Target = toml::from_str(body).map_err(|error| format!("targets.toml: [{name}]: {error}"))?;
    finished(&mut target)?;
    Ok(BTreeMap::from([(name.to_owned(), target)]))
}

#[derive(Debug, PartialEq)]
pub enum Stop {
    Assembly,
    Object,
    Executable,
}

#[derive(Debug, PartialEq)]
pub enum Input {
    Source(String),
    Assemble(String),
    Object(String),
}

#[derive(Debug, PartialEq)]
pub struct Build {
    pub stop: Stop,
    pub output: Option<String>,
    /// `-O` argument: `0`, `1`, `2`, `3`, `s`, `z`.
    pub level: String,
    pub clang: Vec<String>,
    pub llc: Vec<String>,
    pub link: Vec<String>,
    pub inputs: Vec<Input>,
}

#[derive(Debug, PartialEq)]
pub enum Job {
    /// Clang as is.
    Passthrough(Vec<String>),
    Build(Build),
}

const TAKES_VALUE: &[&str] = &[
    "-o",
    "-x",
    "-I",
    "-D",
    "-U",
    "-include",
    "-isystem",
    "-iquote",
    "-idirafter",
    "-isysroot",
    "-MF",
    "-MT",
    "-MQ",
    "-Xclang",
    "-Xlinker",
    "-mllvm",
    "-L",
    "-l",
    "-T",
    "-z",
    "-framework",
    "-arch",
    "-target",
];
/// The backend's own flags (llrm-llc's `Flags`), which clang does not know.
const LLC_FLAGS: &[&str] = &[
    "-mstack-is-data",
    "-mno-stack-is-data",
    "-mfar-bss",
    "-mno-far-bss",
    "-mfar-bss-init",
    "-mno-far-bss-init",
    "-mregcall-default",
    "-mvectorcall-default",
    "-mwatcom-library",
    "-mc-library",
    "-mbss-begin",
    "-mno-bss-begin",
    "-fstack-usage",
    "-ffloat-store",
    "-fverify-ir",
    "-fno-float-store",
    "-fwhole-program",
    "-fno-whole-program",
];
const LLC_PREFIXES: &[&str] = &[
    "--isel=",
    "-fobject-format=",
    "-mcode-segment=",
    "-fno-inline=",
    "-Wstack-usage=",
    "-fexcess-precision=",
    "-mstack-alignment=",
];
/// The passes `-f[no-]PASS` switches in the backend's pipeline.
const BACKEND_PASSES: &[&str] = &[
    "allocation-search",
    "allocation-search-all",
    "peel-loops",
    "inline-functions-called-once",
    "inline-functions",
    "strength-reduce",
    "lsr",
    "unswitch-loops",
    "loop-interchange",
    "loop-unroll-and-jam",
    "tree-ch",
    "ipa-cp-clone",
    "inline-recursive",
    "gcse",
    "tree-pre",
    "thread-jumps",
    "llrm-speed-rate",
    "llrm-vect-very-cheap",
    "vectorize",
    "tree-loop-vectorize",
    "tree-switch-conversion",
    "jump-tables",
    "tree-dse",
    "tree-dce",
    "tree-sink",
    "llrm-stable-loads",
    "tree-sra",
    "move-loop-invariants",
    "tree-loop-distribute-patterns",
    "optimize-sibling-calls",
];

fn backend_pass(flag: &str) -> Option<&'static str> {
    let name = flag.strip_prefix("-f")?;
    let name = name.strip_prefix("no-").unwrap_or(name);
    BACKEND_PASSES.iter().copied().find(|pass| *pass == name)
}

const REFUSED: &[&str] = &["-fsanitize", "-fprofile", "-fcs-profile", "-flto", "-fmemory-profile"];
/// Whether the row links Open Watcom's library: its functions are `__watcall`.
fn links_watcom(target: &Target) -> bool {
    target.llc.iter().any(|flag| flag == "-mwatcom-library")
}

/// What clang marks each unmarked function with under the command line's
/// `-mabi=` on such a row, and the flag that tells the backend: both halves, so
/// an explicit `__cdecl` stays C's. `regcall` is `__watcall`'s mark too, so
/// regparm3 has its own.
fn default_mark(
    target: &Target,
    build: &Build,
) -> Option<(&'static str, &'static str)> {
    if !links_watcom(target) {
        return None;
    }
    match build.llc.iter().rev().find(|flag| flag.starts_with("-mabi="))?.as_str() {
        "-mabi=watcom" => Some(("regcall", "-mregcall-default")),
        "-mabi=regparm3" => Some(("vectorcall", "-mvectorcall-default")),
        _ => None,
    }
}

/// The first definition, declaration or call whose parameters carry `inreg`:
/// what `-mregparm=N` and `__attribute__((regparm(N)))` make clang write. No
/// backend gives it registers, so an object built that way took its arguments
/// from the stack where its callers put them in registers. On a Watcom row the
/// `inreg` of a `regcall` or marked function is that convention's own.
fn register_parameter<'a>(
    ir: &'a str,
    target: &Target,
) -> Option<&'a str> {
    let own = links_watcom(target);
    ir.lines().find(|line| {
        let line = line.trim_start();
        let words = || line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        (line.starts_with("define ") || line.starts_with("declare ") || line.contains(" call "))
            && words().any(|word| word == "inreg")
            && !(own && words().any(|word| matches!(word, "x86_regcallcc" | "x86_vectorcallcc")))
    })
}

/// Whether the backend places the `inreg` arguments of this build: the 32-bit
/// x86 System V convention does (`inreg_registers`). The last `-mabi=` of the
/// target's backend flags and the command line is the one the backend takes.
fn places_inreg(
    target: &Target,
    build: &Build,
) -> bool {
    let arch = target.triple.split('-').next().unwrap_or_default();
    let abi = target.llc.iter().chain(&build.llc).rev().find(|flag| flag.starts_with("-mabi="));
    matches!(arch, "i386" | "i486" | "i586" | "i686") && abi.is_some_and(|flag| flag == "-mabi=sysv")
}

const PASSTHROUGH: &[&str] = &["-E", "-M", "-MM", "-emit-llvm", "-fsyntax-only", "-###", "-dumpmachine"];

/// The target named by `-target`/`--target=`, and the job the rest of `argv`
/// asks for.
pub fn parse(argv: &[String]) -> Result<(Option<String>, Job), String> {
    let mut target = None;
    let mut build = Build {
        stop: Stop::Executable,
        output: None,
        level: "0".into(),
        clang: vec![],
        llc: vec![],
        link: vec![],
        inputs: vec![],
    };
    let mut passthrough = false;
    let mut at = 0;
    while at < argv.len() {
        let flag = argv[at].as_str();
        let value = |at: &mut usize| -> Result<String, String> {
            *at += 1;
            argv.get(*at).cloned().ok_or_else(|| format!("{flag}: missing value"))
        };
        if let Some(name) = flag.strip_prefix("--target=") {
            target = Some(name.to_owned());
        } else if flag == "-target" {
            target = Some(value(&mut at)?);
        } else if flag == "-o" {
            build.output = Some(value(&mut at)?);
        } else if flag == "-c" {
            build.stop = Stop::Object;
        } else if flag == "-S" {
            build.stop = Stop::Assembly;
        } else if PASSTHROUGH.contains(&flag)
            || flag.starts_with("-print-")
            || flag.starts_with("--version")
            || flag == "-v"
            || flag == "--help"
        {
            passthrough = true;
        } else if let Some(list) = flag.strip_prefix("-fsanitize=").or_else(|| flag.strip_prefix("-fno-sanitize="))
            && list.split(',').all(|name| matches!(name, "bounds" | "stack"))
        {
            // The checks are the backend's (gcc's names, as llrm-cc took them):
            // `stack` checks SP on entry; `bounds` checks nothing in IR, which
            // carries no subscripts.
            build.llc.push(flag.to_owned());
        } else if REFUSED.iter().any(|one| flag.starts_with(one)) {
            return Err(format!("{flag}: not translated yet"));
        } else if flag.starts_with("-g") && flag != "-g0" {
            // clang writes the debug metadata, the backend the format `flag`
            // names.
            if !build.clang.iter().any(|one| one == "-g") {
                // The backend makes the `#dbg_assign`s itself
                // (`AssignmentTrackingPass`).
                build.clang.extend(["-g", "-fdebug-compilation-dir=."].map(str::to_owned));
            }
            build.llc.push(flag.to_owned());
        } else if let Some(level) = flag.strip_prefix("-O") {
            build.level = match level {
                "" => "1".into(),
                "fast" => "3".into(),
                "g" => "1".into(),
                other => other.to_owned(),
            };
            // clang has no -Omax: its top level is -O3.
            build.clang.push(if level == "max" { "-O3".to_owned() } else { flag.to_owned() });
        } else if flag.starts_with("-mabi=") {
            // The backend's convention (clang's own -mabi is for other
            // targets); it follows the table's. Only the convention: Open
            // Watcom's unsigned `char` is the source's -funsigned-char.
            // Nib's generated header spells the convention `__watcall`, which
            // the rows without watcom.h do not know; watcom.h redefines it.
            if flag == "-mabi=watcom" {
                build.clang.push("-D__watcall=".to_owned());
            }
            build.llc.push(flag.to_owned());
        } else if flag == "-mllvm" {
            // LLVM options of the middle end are the backend's
            // (`-unroll-runtime`); the rest are clang's.
            let option = value(&mut at)?;
            let target = if option.starts_with("-unroll-runtime") { &mut build.llc } else { &mut build.clang };
            target.push(flag.to_owned());
            target.push(option);
        } else if flag == "-funroll-loops" || flag == "-fno-unroll-loops" {
            build.clang.push(flag.to_owned());
            build.llc.push(flag.to_owned());
        } else if flag.starts_with("-march=") || flag.starts_with("-mtune=") {
            // The backend prices and selects for the CPU as clang does.
            build.clang.push(flag.to_owned());
            build.llc.push(flag.to_owned());
        } else if let Some(pass) = backend_pass(flag) {
            // The pipeline's `-f[no-]PASS` switches are the backend's; clang
            // takes the inliner's and `-f[no-]vectorize` too.
            if matches!(pass, "inline-functions" | "vectorize") {
                build.clang.push(flag.to_owned());
            }
            build.llc.push(flag.to_owned());
        } else if LLC_FLAGS.contains(&flag)
            || is_section_switch(flag)
            || LLC_PREFIXES.iter().any(|one| flag.starts_with(one))
        {
            build.llc.push(flag.to_owned());
        } else if flag == "--dump" {
            // llrm-cc's switch: each backend stage written to the directory.
            build.llc.push(flag.to_owned());
            build.llc.push(value(&mut at)?);
        } else if flag.starts_with("--dump=") {
            build.llc.push(flag.to_owned());
        } else if flag == "-l" || flag == "-L" || flag == "-Xlinker" {
            build.link.push(flag.to_owned());
            build.link.push(value(&mut at)?);
        } else if flag.starts_with("-l")
            || flag.starts_with("-L")
            || flag.starts_with("-Wl,")
            || flag.starts_with("-fuse-ld=")
            || ["-shared", "-static", "-pthread", "-rdynamic", "-nostdlib", "-nostartfiles", "-s", "-pie", "-no-pie"]
                .contains(&flag)
        {
            build.link.push(flag.to_owned());
        } else if flag.starts_with('-') && flag.len() > 1 {
            build.clang.push(flag.to_owned());
            if TAKES_VALUE.contains(&flag) {
                build.clang.push(value(&mut at)?);
            }
        } else {
            let lower = flag.to_ascii_lowercase();
            let ext = Path::new(&lower).extension().and_then(|one| one.to_str()).unwrap_or_default().to_owned();
            build
                .inputs
                .push(
                    match ext.as_str() {
                        "c" | "cc" | "cpp" | "cxx" | "c++" | "i" | "ii" => Input::Source(flag.to_owned()),
                        "s" => Input::Assemble(flag.to_owned()),
                        _ => Input::Object(flag.to_owned()),
                    },
                );
        }
        at += 1;
    }
    if passthrough || build.inputs.is_empty() {
        let skip: Vec<usize> = argv
            .iter()
            .enumerate()
            .filter(|(_, one)| one.as_str() == "-target" || one.starts_with("--target="))
            .flat_map(|(at, one)| if one == "-target" { vec![at, at + 1] } else { vec![at] })
            .collect();
        let kept = argv.iter().enumerate().filter(|(at, _)| !skip.contains(at)).map(|(_, one)| one.clone()).collect();
        return Ok((target, Job::Passthrough(kept)));
    }
    Ok((target, Job::Build(build)))
}

pub fn target_named<'a>(
    table: &'a BTreeMap<String, Target>,
    name: &str,
) -> Result<&'a Target, String> {
    table
        .get(name)
        .or_else(|| table.values().find(|one| one.triple == name))
        .ok_or_else(
            || format!("no target `{name}`; the table has {}", table.keys().cloned().collect::<Vec<_>>().join(", ")),
        )
}

/// `llrm-llc`'s argument list for one translated unit.
/// The build's flags for clang: all of them, but the code model on a target
/// whose backend takes it (clang refuses it there).
pub fn clang_flags(
    target: &Target,
    build: &Build,
) -> Vec<String> {
    let mut flags: Vec<String> =
        build.clang.iter().filter(|flag| !(target.llc_mcmodel && flag.starts_with("-mcmodel="))).cloned().collect();
    // The backend's refusals name locals.
    flags.push("-fno-discard-value-names".into());
    if let Some((convention, _)) = default_mark(target, build) {
        flags.extend(["-Xclang".to_owned(), format!("-fdefault-calling-conv={convention}")]);
    }
    if unrolls_at_o1(target, build) {
        flags.push("-funroll-loops".into());
    }
    if omits_frame_pointer(target, build) {
        flags.push("-fomit-frame-pointer".into());
    }
    if directs_extern_data(target, build) {
        flags.push("-fdirect-access-external-data".into());
    }
    // Clang takes `-fexcess-precision=` where the backend does not.
    if !target.llc_passes {
        flags.extend(build.llc.iter().filter(|flag| flag.starts_with("-fexcess-precision=")).cloned());
    }
    flags
}

/// Whether the target's `-fPIE` takes `-fdirect-access-external-data` as its
/// default: unless the command line states either
/// `-f[no-]direct-access-external-data`, and never where the last of the
/// `-f[no-]pic`/`-f[no-]pie` family is `-fpic`/`-fPIC` (shared code).
fn directs_extern_data(
    target: &Target,
    build: &Build,
) -> bool {
    target.direct_extern_at_pie
        && build.clang.iter().rev().find_map(|flag| match flag.as_str() {
            "-fpie" | "-fPIE" => Some(true),
            "-fpic" | "-fPIC" | "-fno-pic" | "-fno-PIC" | "-fno-pie" | "-fno-PIE" => Some(false),
            _ => None,
        }) == Some(true)
        && !build
            .clang
            .iter()
            .any(|flag| flag == "-fdirect-access-external-data" || flag == "-fno-direct-access-external-data")
}

/// Whether the target takes `-fomit-frame-pointer` as its default: above -O0,
/// unless the command line states either `-f[no-]omit-frame-pointer`.
fn omits_frame_pointer(
    target: &Target,
    build: &Build,
) -> bool {
    target.omit_frame_pointer_when_optimizing
        && build.level != "0"
        && !build.clang.iter().any(|flag| flag == "-fomit-frame-pointer" || flag == "-fno-omit-frame-pointer")
}

/// Whether the target's `-O1` takes `-funroll-loops` as its default: unless the
/// command line states either `-f[no-]unroll-loops`.
fn unrolls_at_o1(
    target: &Target,
    build: &Build,
) -> bool {
    target.unroll_at_o1
        && build.level == "1"
        && !build.clang.iter().any(|flag| flag == "-funroll-loops" || flag == "-fno-unroll-loops")
}

/// Whether the target's `-O1` takes `-fthread-jumps` as its default: unless the
/// command line states either `-f[no-]thread-jumps`, and only where the backend
/// takes pass switches.
fn threads_jumps_at_o1(
    target: &Target,
    build: &Build,
) -> bool {
    target.thread_jumps_at_o1
        && target.llc_passes
        && build.level == "1"
        && !build.llc.iter().any(|flag| flag == "-fthread-jumps" || flag == "-fno-thread-jumps")
}

/// Whether the target's `-O1` takes `-fllrm-speed-rate` as its default: unless
/// the command line states either spelling, and only where the backend takes
/// pass switches.
fn prices_bytes_at_o1(
    target: &Target,
    build: &Build,
) -> bool {
    target.speed_rate_at_o1
        && target.llc_passes
        && build.level == "1"
        && !build.llc.iter().any(|flag| flag == "-fllrm-speed-rate" || flag == "-fno-llrm-speed-rate")
}

/// Whether the target's `-O1` takes `-fno-inline-recursive` as its default:
/// unless the command line states either `-f[no-]inline-recursive`, and only
/// where the backend takes pass switches.
fn no_recursion_at_o1(
    target: &Target,
    build: &Build,
) -> bool {
    target.no_recursion_at_o1
        && target.llc_passes
        && build.level == "1"
        && !build.llc.iter().any(|flag| flag == "-finline-recursive" || flag == "-fno-inline-recursive")
}

/// Whether the target's `-O1` takes `-ftree-pre` as its default: unless the
/// command line states either `-f[no-]tree-pre`, and only where the backend
/// takes pass switches.
fn pre_at_o1(
    target: &Target,
    build: &Build,
) -> bool {
    target.pre_at_o1
        && target.llc_passes
        && build.level == "1"
        && !build.llc.iter().any(|flag| flag == "-ftree-pre" || flag == "-fno-tree-pre")
}

/// Whether the build links a single C source into an executable on a target
/// that sweeps what `main` does not reach, unless the command line states
/// either `-f[no-]whole-program`.
fn sweeps_whole_program(
    target: &Target,
    build: &Build,
) -> bool {
    target.whole_program
        && build.stop == Stop::Executable
        && matches!(build.inputs.as_slice(), [Input::Source(_)])
        && !build.llc.iter().any(|flag| flag == "-fwhole-program" || flag == "-fno-whole-program")
}

/// Whether `flag` is one of the backend pipeline's `-f[no-]PASS` switches.
fn is_pass_switch(flag: &str) -> bool {
    backend_pass(flag).is_some()
        || flag == "-funroll-loops"
        || flag == "-fno-unroll-loops"
        || flag.starts_with("-fexcess-precision=")
}

fn is_section_switch(flag: &str) -> bool {
    llrm_object::own::OwnSections::default().take(flag)
}

/// The build's switches that the target's backend does not take.
pub fn dropped_switches<'a>(
    target: &Target,
    build: &'a Build,
) -> Vec<&'a str> {
    let dropped =
        |flag: &&str| (!target.llc_passes && is_pass_switch(flag)) || (!target.llc_sections && is_section_switch(flag));
    build.llc.iter().map(String::as_str).filter(dropped).collect()
}

/// What the last of clang's `-f[no-]pic`/`-f[no-]pie` family chose: whether
/// the code is position independent; `None` where none is given.
fn relocation_pic(clang: &[String]) -> Option<bool> {
    clang
        .iter()
        .rev()
        .find_map(
            |flag| match flag.as_str() {
                "-fpic" | "-fPIC" | "-fpie" | "-fPIE" => Some(true),
                "-fno-pic" | "-fno-PIC" | "-fno-pie" | "-fno-PIE" => Some(false),
                _ => None,
            },
        )
}

pub fn llc_args(
    target: &Target,
    build: &Build,
    ir: &Path,
    output: &Path,
) -> Vec<String> {
    let mut args = vec![];
    if target.llc_level {
        args.push(format!("-O{}", build.level));
    }
    args.extend(target.llc.iter().cloned());
    let dropped = dropped_switches(target, build);
    args.extend(build.llc.iter().filter(|flag| !dropped.contains(&flag.as_str())).cloned());
    args.extend(default_mark(target, build).map(|(_, told)| told.to_owned()));
    if unrolls_at_o1(target, build) {
        args.push("-funroll-loops".into());
    }
    if threads_jumps_at_o1(target, build) {
        args.push("-fthread-jumps".into());
    }
    if prices_bytes_at_o1(target, build) {
        args.push("-fllrm-speed-rate".into());
    }
    if pre_at_o1(target, build) {
        args.push("-ftree-pre".into());
    }
    if no_recursion_at_o1(target, build) {
        args.push("-fno-inline-recursive".into());
    }
    if sweeps_whole_program(target, build) {
        args.push("-fwhole-program".into());
    }
    if target.llc_mcmodel {
        args.extend(build.clang.iter().filter(|flag| flag.starts_with("-mcmodel=")).cloned());
    }
    if target.llc_reloc
        && let Some(pic) = relocation_pic(&build.clang)
    {
        args.push(format!("-relocation-model={}", if pic { "pic" } else { "static" }));
    }
    if build.stop == Stop::Assembly {
        args.push("-S".into());
    }
    args.extend(["-o".into(), output.display().to_string(), ir.display().to_string()]);
    args
}

/// `word` with each `{env:NAME}` that is set replaced by its value; one that is
/// not stays, and `unset` names it.
fn with_environment(word: &str) -> String {
    let mut out = word.to_owned();
    while let Some(open) = out.find("{env:") {
        let Some(close) = out[open..].find('}') else { break };
        let name = &out[open + 5..open + close];
        let Some(value) = std::env::var_os(name) else { break };
        out.replace_range(open..=open + close, &value.to_string_lossy());
    }
    out
}

fn unset(word: &str) -> String {
    let name = word.split("{env:").nth(1).and_then(|rest| rest.split('}').next()).unwrap_or(word);
    format!("llrm-cc: the target needs the environment variable {name}")
}

/// Whether the linker is asked to drop what nothing refers to: the last
/// `--[no-]gc-sections` of the `-Wl,` flags.
fn drops_unused(flags: &[String]) -> bool {
    let words = flags.iter().filter_map(|flag| flag.strip_prefix("-Wl,")).flat_map(|words| words.split(','));
    words.filter(|word| matches!(*word, "--gc-sections" | "--no-gc-sections")).last() == Some("--gc-sections")
}

/// The link command: the recipe with its placeholders expanded.
pub fn link_command(
    target: &Target,
    objects: &[String],
    flags: &[String],
    output: &str,
) -> Result<Vec<String>, String> {
    let mut command = vec![];
    for word in &target.link {
        match word.as_str() {
            "{objects}" => command.extend(objects.iter().cloned()),
            "{flags}" => command.extend(flags.iter().cloned()),
            "{gc_sections}" => command.extend(drops_unused(flags).then(|| "--gc-sections".to_owned())),
            "{output}" => command.push(output.to_owned()),
            other if other.contains("{root}") => command.push(with_root(other)),
            other => command.push(other.to_owned()),
        }
    }
    if let Some(open) = command.iter().find(|word| word.contains("{env:")) {
        return Err(unset(open));
    }
    if command.iter().any(|word| word.contains("{ow}")) {
        return Err(missing_ow(&cache_dir()));
    }
    if command.is_empty() {
        return Err("empty link recipe".into());
    }
    Ok(command)
}

/// Whether clang's printed datalayout lays types out as the one the row
/// expects clang to print, which `datalayout` then replaces.
fn clang_layout_matches(
    printed: &str,
    target: &Target,
) -> bool {
    let expected = target.clang_datalayout.as_deref().unwrap_or(&target.datalayout);
    printed == expected || layout_facts(printed) == layout_facts(expected)
}

/// The error for a clang whose datalayout differs from the row's.
fn layout_mismatch(
    path: &str,
    printed: &str,
    target: &Target,
) -> String {
    format!(
        "{path}: clang's datalayout `{printed}` lays types out differently from the row's `{}`",
        target.clang_datalayout.as_deref().unwrap_or(&target.datalayout)
    )
}

/// A row with a `clang_env` needs that clang: its ABI is not the pin's (m16's
/// 16-bit layout, m68k's 2-byte alignment, the 6502's and the Z80's 1-byte
/// one), so the pin's would compile it to another layout, silently where the
/// datalayout strings agree (m68k). The variable, or the fork's own
/// `llrm-clang-*` beside this driver (`beside`), supplies it.
fn missing_clang(
    target: &Target,
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
    beside: impl Fn(&str) -> bool,
) -> Option<String> {
    let name = target.clang_env.as_deref().filter(|name| var(name).is_none() && !beside(name))?;
    Some(format!(
        "{} needs the clang {name} names (its ABI layout is not the pin's clang's): set {name}, or build it with toolchain/clangbuild.sh",
        target.triple
    ))
}

/// The file a release archive carries a fork clang in: `LLRM_CLANG_M16` is
/// `llrm-clang-m16`.
fn fork_file(var: &str) -> String {
    format!(
        "llrm-clang-{}{}",
        var.strip_prefix("LLRM_CLANG_").unwrap_or(var).to_ascii_lowercase(),
        std::env::consts::EXE_SUFFIX
    )
}

fn beside_driver(file: &str) -> Option<PathBuf> {
    std::env::current_exe().ok().map(|one| one.with_file_name(file))
}

fn fork_beside_driver(var: &str) -> bool {
    beside_driver(&fork_file(var)).is_some_and(|path| path.is_file())
}

/// The clang to run: the target's own variable, then the fork's
/// `llrm-clang-*` in this driver's directory for a target with a `clang_env`;
/// for the rest `LLRM_PIN_CLANG`, then the `llrm-clang` a release archive
/// carries there, then the tree toolchain/clangbuild.sh builds for the pin.
fn clang_path(target: &Target) -> PathBuf {
    let fork = target.clang_env.as_deref();
    clang_in(
        fork.and_then(std::env::var_os),
        match fork {
            Some(_) => None,
            None => std::env::var_os("LLRM_PIN_CLANG"),
        },
        beside_driver(&fork.map_or_else(|| format!("llrm-clang{}", std::env::consts::EXE_SUFFIX), fork_file)),
        &cache_dir(),
    )
}

/// Where toolchain/clangbuild.sh puts the pin's clang under the cache directory
/// `cache`.
fn built_pin_clang(cache: &Path) -> PathBuf {
    cache.join("llrm").join(format!("clang-{}", pin().get(..12).unwrap_or_default())).join("bin/clang")
}

fn clang_in(
    own: Option<std::ffi::OsString>,
    pin: Option<std::ffi::OsString>,
    beside: Option<PathBuf>,
    cache: &Path,
) -> PathBuf {
    own.or(pin).map(PathBuf::from).or(beside.filter(|path| path.is_file())).unwrap_or_else(|| built_pin_clang(cache))
}

/// `LLRM_LLC` names the default backend, and its directory is where every
/// other backend is looked for. A set variable is never ignored: it was, for
/// every backend but `llrm-llc`, and an A/B naming another build ran the same
/// backend on both sides. Without it, a backend is looked for beside this
/// driver.
fn llc_path(program: &str) -> PathBuf {
    let beside = std::env::current_exe().ok().map(|one| one.with_file_name(program));
    llc_in(std::env::var_os("LLRM_LLC").map(PathBuf::from).as_deref(), program, beside)
}

fn llc_in(
    named: Option<&Path>,
    program: &str,
    beside: Option<PathBuf>,
) -> PathBuf {
    match named {
        Some(path) if program == default_llc() => path.to_path_buf(),
        Some(path) => path.with_file_name(program),
        None => beside.unwrap_or_else(|| program.into()),
    }
}

fn run(
    program: &Path,
    args: &[String],
) -> Result<(), i32> {
    match Command::new(program).args(args).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("llrm-cc: {}: {error}", program.display());
            Err(127)
        }
    }
}

/// What `clang --version` is not asked twice for: the clang's path, size and
/// modification time, with the pin file it was judged against.
fn pin_stamp(clang: &Path) -> Option<String> {
    let meta = std::fs::metadata(clang).ok()?;
    let modified = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(format!("{}\n{}\n{}\n{PIN_FILE}", clang.display(), meta.len(), modified.as_nanos()))
}

/// Where the stamp of a clang found to be a pin is kept. Any read, write or
/// mismatch falls back to asking the clang.
fn pin_stamp_file(clang: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    clang.hash(&mut hasher);
    std::env::temp_dir().join(format!("llrm-cc-pin-{:016x}", hasher.finish()))
}

fn check_pin(clang: &Path) -> Result<(), String> {
    let stamp = pin_stamp(clang);
    let file = pin_stamp_file(clang);
    if stamp.as_deref().is_some_and(|stamp| std::fs::read_to_string(&file).is_ok_and(|kept| kept == stamp)) {
        return Ok(());
    }
    let out = Command::new(clang).arg("--version").output().map_err(|error| format!("{}: {error}", clang.display()))?;
    let said = String::from_utf8_lossy(&out.stdout);
    if PIN_FILE.lines().filter_map(|line| line.split_whitespace().next()).any(|sha| said.contains(sha)) {
        if let Some(stamp) = stamp {
            let _ = std::fs::write(&file, stamp);
        }
        Ok(())
    } else {
        Err(format!("{} is not the pinned clang {}", clang.display(), pin()))
    }
}

fn datalayout_of(ir: &str) -> Option<&str> {
    ir.lines().find_map(|line| line.strip_prefix("target datalayout = \"")?.split('"').next())
}

fn stem(input: &str) -> String {
    Path::new(input).file_stem().and_then(|one| one.to_str()).unwrap_or("a").to_owned()
}

/// What the target's clang and llc words still name that this machine lacks: an
/// unset `{env:NAME}` or the Open Watcom tree `{ow}`. Said before anything
/// runs, so a missing tree never reads as a failed compile.
fn unresolved(target: &Target) -> Option<String> {
    if let Some(why) = missing_clang(target, |name| std::env::var_os(name), fork_beside_driver) {
        return Some(why);
    }
    let words = || target.clang.iter().chain(&target.llc);
    if let Some(open) = words().find(|word| word.contains("{env:")) {
        return Some(unset(open).trim_start_matches("llrm-cc: ").to_owned());
    }
    words()
        .any(|word| word.contains("{ow}"))
        .then(|| missing_ow(&cache_dir()).trim_start_matches("llrm-cc: ").to_owned())
}

/// Clang's resource dir is `<prefix>/lib/clang/<version>` for the binary at
/// `<prefix>/bin/clang`; `spawn` (`clang -print-resource-dir`, a process per
/// compile) runs only when that layout is absent or ambiguous.
fn resource_include(
    clang: &Path,
    spawn: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    let derived = || {
        let prefix = clang.canonicalize().ok()?.parent()?.parent()?.to_owned();
        let mut versions = std::fs::read_dir(prefix.join("lib/clang"))
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.join("include").is_dir());
        match (versions.next(), versions.next()) {
            (Some(only), None) => Some(only),
            _ => None,
        }
    };
    derived().or_else(spawn)
}

fn build(
    target: &Target,
    build: &Build,
    scratch: &Path,
) -> Result<(), i32> {
    let clang = clang_path(target);
    let fail = |why: String| {
        eprintln!("llrm-cc: {why}");
        1
    };
    if let Some(why) = unresolved(target) {
        return Err(fail(why));
    }
    if build.output.is_some() && build.stop != Stop::Executable && build.inputs.len() > 1 {
        return Err(fail("cannot specify -o with -c or -S and several inputs".into()));
    }
    // `-nostdinc` drops clang's own freestanding headers (`stdint.h`,
    // `stdarg.h`); they go back after the target's.
    let resource: Vec<String> = if target.clang.iter().any(|word| word == "-nostdinc") {
        resource_include(&clang, || {
            Command::new(&clang)
                .arg("-print-resource-dir")
                .output()
                .ok()
                .and_then(|out| String::from_utf8(out.stdout).ok())
                .map(|dir| PathBuf::from(dir.trim()))
        })
        .map(|dir| vec!["-idirafter".to_owned(), format!("{}/include", dir.display())])
        .unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut objects = vec![];
    for (number, input) in build.inputs.iter().enumerate() {
        let single = build.inputs.len() == 1;
        let want = |extension: &str| -> String {
            match (&build.output, build.stop == Stop::Executable) {
                (Some(path), false) if single => path.clone(),
                (_, false) => format!(
                    "{}.{extension}",
                    stem(match input {
                        Input::Source(path) | Input::Assemble(path) | Input::Object(path) => path,
                    })
                ),
                (_, true) => scratch.join(format!("{number}.{extension}")).display().to_string(),
            }
        };
        match input {
            Input::Object(path) => objects.push(path.clone()),
            Input::Assemble(path) => {
                let object = want("o");
                let mut args = target.clang.clone();
                args.extend(build.clang.iter().cloned());
                args.extend(["-c".into(), "-o".into(), object.clone(), path.clone()]);
                run(&clang, &args)?;
                objects.push(object);
            }
            Input::Source(path) => {
                let ir = scratch.join(format!("{}.ll", stem(path)));
                let mut args = target.clang.clone();
                args.extend(resource.iter().cloned());
                args.extend(clang_flags(target, build));
                args.extend(
                    [
                        "-S",
                        "-emit-llvm",
                        "-Xclang",
                        "-emit-llvm-uselists",
                        "-Xclang",
                        "-disable-llvm-passes",
                        "-Xclang",
                        "-disable-O0-optnone",
                        "-o",
                    ]
                    .map(String::from),
                );
                args.extend([ir.display().to_string(), path.clone()]);
                run(&clang, &args)?;
                let text = std::fs::read_to_string(&ir).map_err(|error| fail(format!("{}: {error}", ir.display())))?;
                let text = lifetimes::upgraded(&text);
                if let Some(line) = register_parameter(&text, target).filter(|_| !places_inreg(target, build)) {
                    return Err(fail(format!(
                        "{path}: regparm (an `inreg` parameter) is not translated yet: {}",
                        line.trim()
                    )));
                }
                std::fs::write(&ir, &text).map_err(|error| fail(format!("{}: {error}", ir.display())))?;
                let printed = datalayout_of(&text).unwrap_or_default();
                if !clang_layout_matches(printed, target) {
                    return Err(fail(layout_mismatch(path, printed, target)));
                }
                if printed != target.datalayout {
                    let line = format!("target datalayout = \"{printed}\"");
                    let fixed = text.replacen(&line, &format!("target datalayout = \"{}\"", target.datalayout), 1);
                    std::fs::write(&ir, fixed).map_err(|error| fail(format!("{}: {error}", ir.display())))?;
                }
                let facts = if text.contains(" asm ") {
                    target.description.as_deref().and_then(inline_asm_facts)
                } else {
                    None
                };
                if let Some(facts) = facts.filter(|one| one.flat || text.contains(" asm sideeffect ")) {
                    // flat code: the mode the block is assembled and named in
                    let flat = facts.flat.then_some(facts.bits);
                    let mut scratch_number = 0;
                    let mut assemble = |source: &str| -> Result<Vec<u8>, String> {
                        scratch_number += 1;
                        let (s, o, b) = (
                            scratch.join(format!("{number}.{scratch_number}.s")),
                            scratch.join(format!("{number}.{scratch_number}.o")),
                            scratch.join(format!("{number}.{scratch_number}.bin")),
                        );
                        std::fs::write(&s, source).map_err(|error| error.to_string())?;
                        let ran = |program: &Path, args: &[&str]| {
                            Command::new(program).args(args).status().map(|one| one.success()).unwrap_or(false)
                        };
                        let (sp, op, bp) = (s.display().to_string(), o.display().to_string(), b.display().to_string());
                        let assembler = match flat {
                            Some(llrm_mir::intrinsics::AARCH64) => "aarch64-unknown-none",
                            Some(64) => "x86_64-unknown-none",
                            _ => "i386-unknown-none",
                        };
                        // A block is assembled by the pin clang the route
                        // resolves (`clang_path`);
                        // LLRM_A64_CLANG names one built with the
                        // AArch64 target, and a binutils objcopy for AArch64
                        // (LLRM_A64_OBJCOPY) cuts out its `.text`.
                        let (assembler_program, objcopy) = if flat == Some(llrm_mir::intrinsics::AARCH64) {
                            (
                                std::env::var_os("LLRM_A64_CLANG").map_or_else(|| clang.clone(), PathBuf::from),
                                std::env::var_os("LLRM_A64_OBJCOPY")
                                    .map_or_else(|| PathBuf::from("aarch64-linux-gnu-objcopy"), PathBuf::from),
                            )
                        } else {
                            (clang.clone(), PathBuf::from("objcopy"))
                        };
                        if !ran(&assembler_program, &["-target", assembler, "-x", "assembler", "-c", &sp, "-o", &op]) {
                            return Err(format!(
                                "asm: could not assemble with {} (set LLRM_A64_CLANG to a pin clang with the AArch64 target)\n{source}",
                                assembler_program.display()
                            ));
                        }
                        if !ran(&objcopy, &["-O", "binary", "--only-section=.text", &op, &bp]) {
                            return Err(format!(
                                "asm: could not cut .text with {} (set LLRM_A64_OBJCOPY)\n{source}",
                                objcopy.display()
                            ));
                        }
                        std::fs::read(&b).map_err(|error| error.to_string())
                    };
                    let source = std::fs::read_to_string(&ir).map_err(|e| fail(e.to_string()))?;
                    let translated = if facts.flat {
                        inline_asm::translate_flat(&source, facts, &mut assemble)
                    } else {
                        inline_asm::translate(&source, &facts, &mut assemble)
                    }
                    .map_err(|why| fail(format!("{path}: {why}")))?;
                    std::fs::write(&ir, translated).map_err(|error| fail(format!("{}: {error}", ir.display())))?;
                } else if text.contains(" asm ") {
                    let source = std::fs::read_to_string(&ir).map_err(|e| fail(e.to_string()))?;
                    let hidden =
                        inline_asm::with_empty_asm_hidden(&source).map_err(|why| fail(format!("{path}: {why}")))?;
                    std::fs::write(&ir, hidden).map_err(|error| fail(format!("{}: {error}", ir.display())))?;
                }
                let object = want(if build.stop == Stop::Assembly { "s" } else { "o" });
                // A switch clang got as well is taken there.
                let taken = clang_flags(target, build);
                for flag in
                    dropped_switches(target, build).into_iter().filter(|flag| !taken.iter().any(|one| one == flag))
                {
                    eprintln!("llrm-cc: warning: {flag} is not a switch of this target's backend: ignored");
                }
                run(&llc_path(&target.llc_program), &llc_args(target, build, &ir, Path::new(&object)))?;
                objects.push(object);
            }
        }
    }
    if build.stop == Stop::Executable {
        let output = build.output.clone().unwrap_or_else(|| "a.out".into());
        let command = link_command(target, &objects, &build.link, &output).map_err(fail)?;
        // The start-up and the externals are linked near where the model's code
        // is near.
        let near_code = build.clang.iter().any(|flag| matches!(flag.as_str(), "-mcmodel=small" | "-mcmodel=compact"));
        let mut link = Command::new(&command[0]);
        link.args(&command[1..]);
        // The link script compiles the float helpers with this same driver,
        // wherever cargo put it.
        if let Ok(own) = std::env::current_exe() {
            link.env("LLRM_CC", own);
        }
        if near_code {
            link.env("LLRM_NEAR_CODE", "1");
        }
        // A recipe that builds its runtime builds it for this level.
        link.env("LLRM_LEVEL", &build.level);
        // The recipes' tools build the float support with this driver.
        if let Ok(me) = std::env::current_exe() {
            link.env("LLRM_CC_BIN", me);
        }
        match link.status() {
            Ok(status) if status.success() => {}
            Ok(status) => return Err(status.code().unwrap_or(1)),
            Err(error) => {
                eprintln!("llrm-cc: {}: {error}", command[0]);
                return Err(127);
            }
        }
    }
    Ok(())
}

/// Exit status: the failing tool's, 1 for a refusal of the driver's own.
/// `--os-layer FIELD -m16|-m32`: what the target's OS layer says of C's runtime
/// (the tools that assemble the start-up ask; no clang runs).
pub fn os_layer(argv: &[String]) -> Option<Result<String, String>> {
    let at = argv.iter().position(|one| one == "--os-layer")?;
    let field = argv.get(at + 1).ok_or("--os-layer: expected one argument");
    let mode = argv.iter().find_map(|one| one.strip_prefix("-m").filter(|bits| matches!(*bits, "16" | "32")));
    Some(field.map_err(String::from).and_then(|field| {
        let name = format!("x86-m{}", mode.ok_or("--os-layer needs -m16 or -m32")?);
        let target = llrm_driver::all().into_iter().find(|one| one.name() == name).ok_or("no such target")?;
        let layer = target.os_layer().ok_or("this target has no OS layer")?;
        layer.report(&target.runtime("c").ok_or("this target has no C runtime")?, field)
    }))
}

pub fn run_main(argv: &[String]) -> i32 {
    if let Some(told) = os_layer(argv) {
        return match told {
            Ok(text) => {
                println!("{}", text.trim_end());
                0
            }
            Err(why) => {
                eprintln!("llrm-cc: {why}");
                2
            }
        };
    }
    let go = || -> Result<(), i32> {
        llrm_mir::dumpdir::refuse(argv).map_err(|why| {
            eprintln!("llrm-cc: {why}");
            2
        })?;
        let (named, job) = parse(argv).map_err(|why| {
            eprintln!("llrm-cc: {why}");
            1
        })?;
        let name = named.or_else(|| std::env::var("LLRM_CC_TARGET").ok()).unwrap_or_else(|| DEFAULT_TARGET.into());
        let table = targets_for(TARGETS, &name).map_err(|why| {
            eprintln!("llrm-cc: {why}");
            1
        })?;
        let target = target_named(&table, &name).map_err(|why| {
            eprintln!("llrm-cc: {why}");
            1
        })?;
        if let Some(why) = unresolved(target) {
            eprintln!("llrm-cc: {why}");
            return Err(1);
        }
        check_pin(&clang_path(target)).map_err(|why| {
            eprintln!("llrm-cc: {why}");
            1
        })?;
        match job {
            Job::Passthrough(args) => {
                let mut all = target.clang.clone();
                all.extend(args);
                run(&clang_path(target), &all)
            }
            Job::Build(one) => {
                let scratch = std::env::temp_dir().join(format!("llrm-cc-{}", std::process::id()));
                std::fs::create_dir_all(&scratch).map_err(|error| {
                    eprintln!("llrm-cc: {}: {error}", scratch.display());
                    1
                })?;
                let done = build(target, &one, &scratch);
                let _ = std::fs::remove_dir_all(&scratch);
                done
            }
        }
    };
    go().err().unwrap_or(0)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod llc_env_tests {
    use super::*;

    /// `LLRM_LLC` was read only for `llrm-llc`: an m68k A/B naming another
    /// build's llc ran the sibling backend on both sides and reported 0
    /// diffs.
    #[test]
    fn a_set_llrm_llc_moves_every_backend_not_only_the_default() {
        let named = Path::new("/other/build/llrm-llc");
        let beside = Some(PathBuf::from("/here/llrm-m68k-llc"));
        assert_eq!(llc_in(Some(named), "llrm-m68k-llc", beside.clone()), Path::new("/other/build/llrm-m68k-llc"));
        assert_eq!(llc_in(Some(named), "llrm-llc", beside.clone()), named);
        assert_eq!(llc_in(None, "llrm-m68k-llc", beside), Path::new("/here/llrm-m68k-llc"));
    }
}
