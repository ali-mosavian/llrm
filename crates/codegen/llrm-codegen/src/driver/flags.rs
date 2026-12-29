//! gcc and clang's optimization and code generation options, which every
//! frontend accepts: parsed and mapped here, once.
//!
//! DEVIATE 1: `-fno-inline=NAME` (repeatable) marks the function NAME
//! `noinline`; neither gcc nor clang has the flag (the attribute is written in
//! the source). Why: a BASIC or Nib source cannot carry the attribute, and
//! the bench must keep a kernel a call without `-fno-inline-functions`, which
//! since 5bff5e0746 is the pin's OnlyAlwaysInlining and also keeps the runtime
//! helpers from inlining. Owner: llrm-w-8 (bench). Exit: retire when BASIC and
//! Nib sources can carry `noinline`. Review: 11-30.

use std::path::PathBuf;

use llrm_target::object::Format;
use llrm_transforms::inline::Threshold;
use llrm_transforms::pipeline;

use crate::abi::machine::Machine;
use crate::backend::shadow::Selector;

/// The options' usage line, for a frontend's own.
pub const USAGE: &str = "[-O0|-O1|-O2|-O3|-Omax|-Os|-Oz|-Og] [-f[no-]PASS] [-fno-inline=NAME]... [-disable-lsr] [-f[no-]sanitize=CHECKS] [-f[no-]trapv] [-f[no-]wrapv] [-fexcess-precision=standard|fast] [-f[no-]float-store] [-m16|-m32|-m64] [-march=CPU] [-mtune=CPU] [-mabi=ABI] [-relocation-model=static|pic] [-m[no-]stack-is-data] [-mstack-alignment=N] [-m[no-]far-bss] [-m[no-]far-bss-init] [-m[no-]bss-begin] [-mcode-segment=NAME] [--isel=old|dag|shadow] [--no-midend] [--clocks-per-byte N] [--machine MACHINE] [-fstack-usage] [-Wstack-usage=N] [-fobject-format=omf|elf|macho|coff] [-f[no-]function-sections] [-f[no-]data-sections] [-g] [-o OUTPUT] [-S]";

/// An `-O` level.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level {
    O0,
    O1,
    O2,
    O3,
    /// Every pass on, every budget as the compiler has them: what -O3 was
    /// before it meant gcc's.
    Omax,
    Os,
    Oz,
    /// gcc's -Og, which is -O1 here: no pass removes what a debugger reads.
    Og,
}

impl Level {
    /// The level `-O<text>` names; a bare `-O` is -O1, as in gcc.
    pub fn parse(text: &str) -> Result<Self, String> {
        Ok(match text {
            "0" => Self::O0,
            "" | "1" => Self::O1,
            "2" => Self::O2,
            "3" => Self::O3,
            "max" => Self::Omax,
            "s" => Self::Os,
            "z" => Self::Oz,
            "g" => Self::Og,
            _ => {
                return Err(format!(
                    "unknown optimization level -O{text}; choose -O0, -O1, -O2, -O3, -Omax, -Os, -Oz or -Og"
                ));
            }
        })
    }

    pub fn options(self) -> pipeline::Options {
        match self {
            Self::O0 => pipeline::Options::none(),
            Self::O1 => pipeline::Options::basic(),
            // -O1 less what rewrites a loop a debugger steps through.
            Self::Og => pipeline::Options { loopidioms: false, ..pipeline::Options::basic() },
            Self::O2 => pipeline::Options::standard(),
            Self::O3 => pipeline::Options::speed(),
            Self::Omax => pipeline::Options::aggressive(),
            Self::Os => pipeline::Options::size(),
            Self::Oz => pipeline::Options::min_size(),
        }
    }
}

/// `-f<pass>` or `-fno-<pass>` applied to `options`; false when `flag` names
/// no pass.
pub fn apply_pass_flag(
    options: &mut pipeline::Options,
    flag: &str,
) -> bool {
    if INERT.contains(&flag) {
        return true;
    }
    let Some(name) = flag.strip_prefix("-f") else { return false };
    let (name, on) = name.strip_prefix("no-").map_or((name, true), |rest| (rest, false));
    PASSES
        .iter()
        .find(|(one, _)| *one == name)
        .is_some_and(
            |(_, set)| {
                set(options, on);
                true
            },
        )
}

/// gcc switches for what this pipeline does by the pin's rules: taken,
/// changing nothing, so a gcc or clang command line still builds
/// (`-f[no-]peel-loops`: the translated LoopUnrollPass peels by the pin's
/// rules).
const INERT: &[&str] = &["-fpeel-loops", "-fno-peel-loops"];

/// gcc's `-f` pass names, each with the options it sets.
const PASSES: &[(&str, fn(&mut pipeline::Options, bool))] = &[
    ("allocation-search", |options, on| options.search = on),
    ("allocation-search-all", |options, on| options.exhaustive = on),
    ("unroll-loops", |options, on| {
        options.unroll = on;
        options.loop_unrolling = on;
    }),
    ("inline-functions-called-once", |options, on| options.inline.last = on),
    ("inline-functions", |options, on| {
        options.inline = if !on {
            Threshold { limit: 0, ..options.inline }
        } else if options.inline.limit == 0 {
            Threshold { limit: Threshold::default().limit, ..options.inline }
        } else {
            options.inline
        }
    }),
    ("strength-reduce", |options, on| options.strength = on),
    ("lsr", |options, on| options.lsr = on),
    ("unswitch-loops", |options, on| options.unswitch = on),
    ("split-loops", |options, on| options.split_loops = on),
    ("loop-interchange", |options, on| options.interchange = on),
    ("loop-unroll-and-jam", |options, on| options.unroll_and_jam = on),
    ("tree-loop-vectorize", |options, on| options.vectorize = on),
    // clang's name for it.
    ("vectorize", |options, on| options.vectorize = on),
    ("llrm-vect-very-cheap", |options, on| options.vect_very_cheap = on),
    ("tree-ch", |options, on| options.copy_headers = on),
    ("ipa-cp-clone", |options, on| options.inline.cp_clone = Some(on)),
    ("inline-recursive", |options, on| options.inline.recursive = Some(on)),
    ("gcse", |options, on| (options.forward, options.drop_loads) = (on, on)),
    ("tree-pre", |options, on| options.pre = on),
    ("thread-jumps", |options, on| options.thread_jumps = on),
    ("backward-threading", |options, on| options.backward_threading = on),
    ("llrm-speed-rate", |options, on| options.speed_rate = on),
    ("tree-switch-conversion", |options, on| options.switch_conversion = on),
    ("jump-tables", |options, on| options.jump_tables = on),
    ("tree-dse", |options, on| options.drop_stores = on),
    ("tree-dce", |options, on| options.dead = on),
    ("tree-sink", |options, on| options.sink = on),
    ("aarch64-atomic-cfg-tidy", |options, on| options.atomic_cfg_tidy = on),
    ("llrm-cgpaddr", |options, on| options.cgpaddr = on),
    ("llrm-typepromotion", |options, on| options.typepromotion = on),
    ("llrm-stable-loads", |options, on| options.stable_loads = on),
    ("tree-sra", |options, on| options.promote = on),
    ("move-loop-invariants", |options, on| options.hoist = on),
    ("tree-loop-distribute-patterns", |options, on| options.loopidioms = on),
    ("optimize-sibling-calls", |options, on| options.sibcalls = on),
];

/// The run-time checks `-fsanitize` names, gcc's: what BC's /D checks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Sanitize {
    /// `bounds`: array subscripts.
    pub bounds: bool,
    /// `integer-divide-by-zero`: integer division, where the processor
    /// would trap.
    pub integer_divide_by_zero: bool,
    /// `signed-integer-overflow`, or `-ftrapv`: integer arithmetic and
    /// narrowing.
    pub signed_integer_overflow: bool,
    /// `stack`: each procedure's entry compares SP with the runtime's limit.
    /// Not part of `undefined`, as gcc's `-fstack-check` is not.
    pub stack: bool,
}

impl Sanitize {
    /// Each check `list` names, `undefined` all of them, set to `on`.
    fn set(
        &mut self,
        list: &str,
        on: bool,
    ) -> Result<(), String> {
        for name in list.split(',') {
            match name {
                "bounds" => self.bounds = on,
                "integer-divide-by-zero" => self.integer_divide_by_zero = on,
                "signed-integer-overflow" => self.signed_integer_overflow = on,
                "stack" => self.stack = on,
                "undefined" => {
                    *self =
                        Self { bounds: on, integer_divide_by_zero: on, signed_integer_overflow: on, stack: self.stack }
                }
                _ => {
                    return Err(format!(
                        "unknown sanitizer {name}; choose bounds, integer-divide-by-zero, signed-integer-overflow, stack or undefined"
                    ));
                }
            }
        }
        Ok(())
    }
}

/// The options, as given.
#[derive(Clone, Debug)]
pub struct Flags {
    pub level: Level,
    /// Each `-f` as (index into `PASSES`, on), in order. gcc applies them
    /// over the level wherever they stand.
    passes: Vec<(usize, bool)>,
    /// `-mllvm -unroll-runtime[=0|1]`.
    unroll_runtime: Option<bool>,
    /// `-march=`: the CPU, by the name the target's `timings.times` gives
    /// gcc's.
    march: Option<String>,
    /// `-mtune=`: the CPU the code is priced for, where that is not the
    /// `-march` one.
    mtune: Option<String>,
    machine: Option<PathBuf>,
    /// `-m16`, `-m32`, `-m64`: the target to build for, by the number its
    /// description gives.
    mode: Option<u32>,
    /// `-relocation-model=static|pic`: whether symbol addresses are absolute or
    /// from the instruction pointer; the module's "PIC Level" flag when absent.
    relocation_pic: Option<bool>,
    /// `-mcmodel=small|medium|large`: the code model of real mode's segmented
    /// memory; the target's own (medium) when absent.
    code_model: Option<String>,
    /// `-m[no-]stack-is-data`: whether the stack lives in the data group.
    stack_is_data: Option<bool>,
    /// `-mstack-alignment=N` (the pin's llc `-stack-alignment`): the bytes the
    /// stack is a multiple of at every call, the ABI's (i386 System V on
    /// Linux: 16); the convention's own when absent.
    stack_alignment: Option<i64>,
    far_bss: Option<bool>,
    far_bss_init: Option<bool>,
    bss_begin: Option<bool>,
    /// `-mcode-segment=NAME`: every module's code goes in the segment NAME, not
    /// in `<MODULE>_TEXT`: the near calls and jumps between modules reach.
    code_segment: Option<String>,
    /// `--clocks-per-byte N`: the clocks an inline must save for each byte of
    /// code it adds (default 16; 0 allows no growth).
    milliclocks_per_byte: Option<i64>,
    pub output: Option<PathBuf>,
    /// `-S`: assembly rather than an object.
    pub assembly: bool,
    /// `-flto`: the object carries its IR beside its code.
    pub lto: bool,
    /// `-ffunction-sections`, `-fdata-sections`. On OMF each function is a
    /// COMDAT, and data is not split.
    pub own_sections: llrm_object::own::OwnSections,
    pub sanitize: Sanitize,
    /// `-fwrapv`: signed arithmetic wraps, so a front end states no no-overflow
    /// promise of it.
    pub wrapv: bool,
    /// `-fexcess-precision=standard` or `-ffloat-store`: a float conversion,
    /// and in BASIC what is stored to a SINGLE or DOUBLE variable, is
    /// rounded to its type, as the language says; off (gcc's `fast`), x87 keeps
    /// the wider value in its register.
    pub float_store: bool,
    /// `-mregcall-default`, `-mvectorcall-default`: the convention the front
    /// end marked each unmarked function with (clang's
    /// `-fdefault-calling-conv=`), so `ccc` is an explicit `__cdecl`.
    pub default_mark: Option<u32>,
    /// `-mwatcom-library`: the program links Open Watcom's library, whose
    /// functions, and the `main` its start-up calls, are `__watcall` whatever
    /// the ABI is.
    pub watcom_library: bool,
    /// `-fallow-pending-abi`: emit for a platform whose description says its
    /// ABI is not yet carried.
    pub allow_pending_abi: bool,
    /// `-frame-pointer=<all|non-leaf|non-leaf-no-reserve|reserved|none>`, the
    /// pin's `cl::opt` of `CommandFlags.cpp` (:204): the `"frame-pointer"`
    /// attribute of each function that has none.
    pub frame_pointer: Option<String>,
    /// `-mc-library`: the library's functions (`cos`, `strlen`) keep their
    /// C convention, as the Borland library the program links has them.
    pub c_library: bool,
    /// `-g`: debug information, in the object format's own format unless
    /// `-gcodeview`, `-gdwarf[-N]` or `-gtd` says which.
    pub debug: bool,
    pub debug_format: llrm_debug::Format,
    /// `-gdwarf` without a version: the target's default.
    dwarf_unversioned: bool,
    /// `-fobject-format=`: the object format to write, where the target has
    /// more than its default.
    pub object_format: Option<Format>,
    /// `-mabi=`: the ABI an unmarked function has, by the family name the
    /// target's `calling.toml` gives; its default without.
    pub abi: Option<String>,
    /// `-fstack-usage`.
    pub stack_usage: bool,
    /// `-Wstack-usage=N`.
    pub stack_limit: Option<i64>,
    /// `-fno-inline=NAME`, each: the function NAME is `noinline`.
    pub no_inline: Vec<String>,
    /// `--isel=`: the instruction selector.
    pub isel: Option<Selector>,
    /// `--no-midend`: the mid-end pipeline is skipped, the backend taking the
    /// module as given.
    pub no_midend: bool,
    /// `--llc-passes-only`: only the passes the pin's `llc` runs.
    pub llc_passes_only: bool,
}

impl Default for Flags {
    fn default() -> Self {
        Self {
            wrapv: false,
            float_store: false,
            default_mark: None,
            watcom_library: false,
            allow_pending_abi: false,
            frame_pointer: None,
            c_library: false,
            level: Level::O2,
            passes: Vec::new(),
            unroll_runtime: None,
            march: None,
            mtune: None,
            machine: None,
            mode: None,
            code_model: None,
            relocation_pic: None,
            stack_is_data: None,
            stack_alignment: None,
            far_bss: None,
            far_bss_init: None,
            bss_begin: None,
            code_segment: None,
            milliclocks_per_byte: None,
            output: None,
            assembly: false,
            lto: false,
            own_sections: Default::default(),
            sanitize: Sanitize::default(),
            debug: false,
            abi: None,
            debug_format: Default::default(),
            dwarf_unversioned: false,
            object_format: None,
            stack_usage: false,
            stack_limit: None,
            no_inline: Vec::new(),
            isel: None,
            no_midend: false,
            llc_passes_only: false,
        }
    }
}

impl Flags {
    /// Takes `argv[*at]`, and its value, when it is one of these options,
    /// leaving `*at` on the last argument taken. False leaves it to the
    /// frontend.
    pub fn take(
        &mut self,
        argv: &[String],
        at: &mut usize,
    ) -> Result<bool, String> {
        let argument = argv[*at].as_str();
        let (flag, inline) = match argument.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value)),
            _ => (argument, None),
        };
        let mut value = |name: &str| -> Result<String, String> {
            if let Some(value) = inline {
                return Ok(value.to_owned());
            }
            *at += 1;
            argv.get(*at).cloned().ok_or_else(|| format!("argument {name}: expected one argument"))
        };
        match flag {
            "-o" | "--output" => self.output = Some(PathBuf::from(value("-o/--output")?)),
            "-S" => self.assembly = true,
            "-flto" => self.lto = true,
            _ if self.own_sections.take(flag) => {}
            // LLVM's `-disable-lsr` (TargetPassConfig), also
            // as `-mllvm -disable-lsr`.
            "-disable-lsr" => self.disable_lsr(),
            "-mllvm" => match value("-mllvm")?.as_str() {
                "-disable-lsr" => self.disable_lsr(),
                // LLVM's `-unroll-runtime[=bool]` (cl::opt, LoopUnrollPass)
                "-unroll-runtime" | "-unroll-runtime=1" | "-unroll-runtime=true" => self.unroll_runtime = Some(true),
                "-unroll-runtime=0" | "-unroll-runtime=false" => self.unroll_runtime = Some(false),
                other => {
                    return Err(format!(
                        "unknown -mllvm option {other}; the ones are -disable-lsr and -unroll-runtime[=0|1]"
                    ));
                }
            },
            "-g" => (self.debug, self.debug_format) = (true, Default::default()),
            "-g0" => self.debug = false,
            "-gcodeview" => (self.debug, self.debug_format) = (true, llrm_debug::Format::CodeView),
            "-gdwarf" | "-gdwarf-5" => {
                (self.debug, self.debug_format) = (true, llrm_debug::Format::Dwarf { version: 5 });
                self.dwarf_unversioned = flag == "-gdwarf";
            }
            "-gdwarf-4" => {
                (self.debug, self.debug_format) = (true, llrm_debug::Format::Dwarf { version: 4 });
                self.dwarf_unversioned = false;
            }
            "-gdwarf-3" => {
                (self.debug, self.debug_format) = (true, llrm_debug::Format::Dwarf { version: 3 });
                self.dwarf_unversioned = false;
            }
            "-gdwarf-2" => {
                (self.debug, self.debug_format) = (true, llrm_debug::Format::Dwarf { version: 2 });
                self.dwarf_unversioned = false;
            }
            "-gtd" => (self.debug, self.debug_format) = (true, llrm_debug::Format::TurboDebugger),
            "-mstack-is-data" => self.stack_is_data = Some(true),
            "-mno-stack-is-data" => self.stack_is_data = Some(false),
            "-mregcall-default" => self.default_mark = Some(llrm_mir::opcode::REGCALL),
            "-mvectorcall-default" => self.default_mark = Some(llrm_mir::opcode::VECTORCALL),
            "-mwatcom-library" => self.watcom_library = true,
            _ if flag.starts_with("-mstack-alignment=") => {
                let text = &flag["-mstack-alignment=".len()..];
                self.stack_alignment = Some(
                    text.parse::<i64>()
                        .ok()
                        .filter(|bytes| *bytes >= 4 && bytes.count_ones() == 1)
                        .ok_or_else(|| format!("{flag}: a power of two of at least 4"))?,
                );
            }
            "-fallow-pending-abi" => self.allow_pending_abi = true,
            _ if flag.starts_with("-frame-pointer=") => {
                let policy = &flag["-frame-pointer=".len()..];
                if !["all", "non-leaf", "non-leaf-no-reserve", "reserved", "none"].contains(&policy) {
                    return Err(format!(
                        "-frame-pointer={policy}: expected all, non-leaf, non-leaf-no-reserve, reserved or none"
                    ));
                }
                self.frame_pointer = Some(policy.to_owned());
            }
            "-mc-library" => self.c_library = true,
            "-mfar-bss" => self.far_bss = Some(true),
            "-mno-far-bss" => self.far_bss = Some(false),
            "-mfar-bss-init" => self.far_bss_init = Some(true),
            "-mno-far-bss-init" => self.far_bss_init = Some(false),
            _ if flag.starts_with("-mcode-segment=") => {
                self.code_segment = Some(flag["-mcode-segment=".len()..].to_owned())
            }
            "-mbss-begin" => self.bss_begin = Some(true),
            "-mno-bss-begin" => self.bss_begin = Some(false),
            "--clocks-per-byte" => {
                let text = value("--clocks-per-byte")?;
                let clocks = text.parse::<f64>().ok().filter(|clocks| clocks.is_finite() && *clocks >= 0.0);
                self.milliclocks_per_byte = Some(
                    (clocks.ok_or_else(|| format!("--clocks-per-byte {text}: expected a number of clocks"))? * 1000.0)
                        .round() as i64,
                );
            }
            "--isel" => self.isel = Some(Selector::parse(&value("--isel")?)?),
            "--no-midend" => self.no_midend = true,
            "--llc-passes-only" => self.llc_passes_only = true,
            "--machine" => self.machine = Some(PathBuf::from(value("--machine")?)),
            _ if flag.starts_with("-O") => self.level = Level::parse(&flag[2..])?,
            _ if Self::mode_flag(flag).is_some() => self.set_mode(Self::mode_flag(flag), flag)?,
            "--memory-model" => {
                let model = value("--memory-model")?;
                let mode = match model.as_str() {
                    "real16" => 16,
                    "flat32" => 32,
                    "flat64" => 64,
                    _ => return Err(format!("--memory-model={model}: expected real16, flat32 or flat64")),
                };
                self.set_mode(Some(mode), &format!("--memory-model={model}"))?
            }
            _ if flag.starts_with("-relocation-model=") => {
                self.relocation_pic = Some(match &flag["-relocation-model=".len()..] {
                    "static" => false,
                    "pic" => true,
                    _ => return Err(format!("{flag}: expected static or pic")),
                });
            }
            _ if flag.starts_with("-mcmodel=") => {
                let model = &flag["-mcmodel=".len()..];
                if !matches!(model, "small" | "medium" | "large") {
                    return Err(format!("{flag}: expected small, medium or large"));
                }
                self.code_model = Some(model.to_owned());
            }
            _ if flag.starts_with("-march=") => self.march = Some(flag["-march=".len()..].to_owned()),
            _ if flag.starts_with("-mtune=") => self.mtune = Some(flag["-mtune=".len()..].to_owned()),
            "-fstack-usage" => self.stack_usage = true,
            "-fverify-ir" => llrm_support::debug::require_verification(),
            _ if flag.starts_with("-Wstack-usage=") => {
                let limit = &flag["-Wstack-usage=".len()..];
                self.stack_limit =
                    Some(limit.parse().map_err(|_| format!("-Wstack-usage={limit}: expected a number of bytes"))?);
            }
            _ if flag.starts_with("-mabi=") => self.abi = Some(flag["-mabi=".len()..].to_owned()),
            _ if flag.starts_with("-fobject-format=") => {
                self.object_format =
                    Some(Format::parse(&flag["-fobject-format=".len()..]).map_err(|error| format!("{flag}: {error}"))?)
            }
            _ if flag.starts_with("-fno-inline=") => {
                let name = &flag["-fno-inline=".len()..];
                if name.is_empty() {
                    return Err("-fno-inline=: expected a function name".to_owned());
                }
                self.no_inline.push(name.to_owned());
            }
            "-fwrapv" | "-fno-wrapv" => self.wrapv = flag == "-fwrapv",
            "-fexcess-precision=standard" | "-ffloat-store" => self.float_store = true,
            "-fexcess-precision=fast" | "-fno-float-store" => self.float_store = false,
            "-ftrapv" | "-fno-trapv" => self.sanitize.signed_integer_overflow = flag == "-ftrapv",
            _ if flag.starts_with("-fsanitize=") => self.sanitize.set(&flag["-fsanitize=".len()..], true)?,
            _ if flag.starts_with("-fno-sanitize=") => self.sanitize.set(&flag["-fno-sanitize=".len()..], false)?,
            _ if INERT.contains(&flag) => {}
            _ if flag.starts_with("-f") => {
                let (name, on) = match flag[2..].strip_prefix("no-") {
                    Some(name) => (name, false),
                    None => (&flag[2..], true),
                };
                let known = PASSES
                    .iter()
                    .position(|(one, _)| *one == name)
                    .ok_or_else(
                        || format!(
                            "unknown option {flag}; the passes are {}",
                            PASSES.iter().map(|(one, _)| format!("-f{one}")).collect::<Vec<_>>().join(", ")
                        ),
                    )?;
                self.passes.push((known, on));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn disable_lsr(&mut self) {
        let lsr = PASSES.iter().position(|(one, _)| *one == "lsr").expect("the lsr pass");
        self.passes.push((lsr, false));
    }

    /// The convention an unmarked function has on `target`: the `-mabi=`
    /// family's, else the target's default.
    pub fn convention(
        &self,
        target: &dyn llrm_target::Target,
    ) -> Result<&'static llrm_target::calling::Convention, String> {
        target
            .calling()
            .chosen(self.abi.as_deref())
            .map_err(|error| format!("-mabi={}: {error}", self.abi.as_deref().unwrap_or_default()))
    }

    /// The object format to write for `target`: `-fobject-format=`, else the
    /// target's default.
    pub fn format(
        &self,
        target: &dyn llrm_target::Target,
    ) -> Result<Format, String> {
        target.object().choose(target.name(), self.object_format)
    }

    /// The number `-m16`, `-m32`, `-m64` give: the one parser of the flag.
    pub fn mode_flag(argument: &str) -> Option<u32> {
        let digits = argument.strip_prefix("-m")?;
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        digits.parse().ok()
    }

    /// The `-m` number given, if any: the target whose description names it.
    pub fn mode(&self) -> Option<u32> {
        self.mode
    }

    /// `-relocation-model=`, if given: whether the code is position
    /// independent.
    pub fn relocation_pic(&self) -> Option<bool> {
        self.relocation_pic
    }

    /// `-mcmodel=`, if given.
    pub fn code_model(&self) -> Option<&str> {
        self.code_model.as_deref()
    }

    /// Sets the memory model by its number; a second spelling of another model
    /// is an error.
    fn set_mode(
        &mut self,
        mode: Option<u32>,
        spelled: &str,
    ) -> Result<(), String> {
        if self.mode.is_some() && mode.is_some() && self.mode != mode {
            return Err(format!("{spelled} conflicts with -m{}", self.mode.unwrap_or_default()));
        }
        self.mode = mode;
        Ok(())
    }

    /// The pipeline's options: the level's, then each `-f`.
    pub fn pipeline(&self) -> pipeline::Options {
        let mut options = self.level.options();
        for &(pass, on) in &self.passes {
            PASSES[pass].1(&mut options, on);
        }
        if let Some(clocks) = self.milliclocks_per_byte {
            options.limits.milliclocks_per_byte = clocks;
        }
        options.unroll_runtime = self.unroll_runtime;
        options
    }

    /// The CPU `-mtune`, else `-march`, names for `target`, if either is given.
    fn cpu(
        &self,
        target: &dyn llrm_target::Target,
    ) -> Result<Option<String>, String> {
        let (option, name) = match (&self.mtune, &self.march) {
            (Some(name), _) => ("-mtune", name),
            (None, Some(name)) => ("-march", name),
            _ => return Ok(None),
        };
        match target.march(name) {
            Some(cpu) => Ok(Some(cpu.to_owned())),
            None => Err(format!("unknown {option}={name}; {} has {}", target.name(), target.marches().join(", "))),
        }
    }

    /// `default`, or the `--machine` description, on the CPU `-march` or
    /// `-mtune` names for `target`.
    pub fn machine(
        &self,
        target: &dyn llrm_target::Target,
        default: Machine,
    ) -> Result<Machine, String> {
        let mut machine = match &self.machine {
            Some(path) => Machine { layout: default.layout.clone(), ..Machine::load(path, &default.cpu)? },
            None => default,
        };
        if let Some(cpu) = self.cpu(target)? {
            machine.cpu = cpu;
        }
        if let Some(stack_is_data) = self.stack_is_data {
            machine.segments.as_mut().ok_or("-mstack-is-data needs a segmented machine")?.stack_is_data = stack_is_data;
        }
        if let Some(far_bss) = self.far_bss {
            machine.far_bss = far_bss;
        }
        if let Some(far_bss_init) = self.far_bss_init {
            machine.far_bss_init = far_bss_init;
        }
        if let Some(bss_begin) = self.bss_begin {
            machine.bss_begin = bss_begin;
        }
        Ok(machine)
    }

    /// The driver's options for `machine`.
    pub fn driver(
        &self,
        machine: Machine,
        arch: std::rc::Rc<dyn llrm_target::Target>,
        selection: &'static crate::backend::isel::Compiled,
    ) -> super::Options {
        // The object format the target writes: what the debug writer is asked
        // about (frame cells, ranges) is that writer's, whichever frontend it
        // is.
        let object_format = self.format(&*arch).map_or("omf", |format| format.name());
        let debug_format = match self.debug_format {
            llrm_debug::Format::Dwarf { .. } if self.dwarf_unversioned => {
                llrm_debug::Format::Dwarf { version: arch.object().dwarf_version }
            }
            other => other,
        };
        super::Options {
            object_format,
            debug_format,
            pipeline: self.pipeline(),
            stack_usage: self.stack_usage,
            stack_limit: self.stack_limit,
            no_inline: self.no_inline.clone(),
            stack_check: self.sanitize.stack,
            isel: self.isel.unwrap_or_else(|| Selector::for_target(&*arch)),
            no_midend: self.no_midend,
            llc_passes_only: self.llc_passes_only,
            abi: self.abi.clone(),
            float_store: self.float_store,
            stack_alignment: self.stack_alignment,
            code_segment: self.code_segment.clone(),
            ..super::Options::new(machine, arch, selection)
        }
    }
}

/// Writes `bytes` to `path`, or to standard output where `path` is `-`, as
/// gcc's `-o -` does.
pub fn write_output(
    path: &std::path::Path,
    bytes: impl AsRef<[u8]>,
) -> std::io::Result<()> {
    if path == std::path::Path::new("-") {
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        out.write_all(bytes.as_ref())?;
        return out.flush();
    }
    std::fs::write(path, bytes)
}

#[cfg(test)]
#[path = "flags_tests.rs"]
mod flags_tests;

#[cfg(test)]
mod retired_flags_tests {
    use super::*;

    /// `-fllrm-spares` and `-fllrm-homes` switched on two llrm-only module
    /// passes that had no measured win and were retired; the flags are
    /// unknown now, not silently accepted.
    #[test]
    fn the_retired_spares_and_homes_flags_are_not_pass_flags() {
        let mut options = pipeline::Options::none();
        for flag in ["-fllrm-spares", "-fllrm-homes", "-fno-llrm-spares", "-fno-llrm-homes"] {
            assert!(!apply_pass_flag(&mut options, flag), "{flag}");
        }
        assert!(apply_pass_flag(&mut options, "-fllrm-stable-loads"), "premise: a live flag of the table");
    }
}
