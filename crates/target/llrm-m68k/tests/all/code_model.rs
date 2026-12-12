//! A global past 32 KiB of the code cannot be PC-relative: `lea (to,%pc), %a0`
//! has a 16-bit displacement, and the assembler relaxes only branches ("value
//! of 000110f0 too large for field of 2 bytes", 16 sweep cells). The pin picks
//! the form by code model; small is PC-relative, medium is absolute on the
//! 68000 and 68010, large is absolute everywhere
//! (`M68kSubtarget::classifyGlobalReference`).

use std::process::Command;

use llrm_m68k::compile::CodeModel;
use llrm_m68k::driver::{Level, assembly_in, cpu_of, object_in};

use crate::support;

const IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
@to = global [70016 x i8] zeroinitializer, align 2
define i8 @f(i32 %i) {
  %j = add i32 %i, 1
  %p = getelementptr [70016 x i8], ptr @to, i32 0, i32 %j
  %v = load i8, ptr %p
  ret i8 %v
}
";

fn asm(
    cpu: &str,
    model: CodeModel,
) -> String {
    assembly_in(IR, cpu_of(cpu).unwrap(), Level::O2, false, None, model).expect("compiles")
}

const ADDRESS_IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
@to = global [70016 x i8] zeroinitializer, align 2
define ptr @addr() { ret ptr @to }
";

#[test]
fn an_unknown_model_is_refused_not_dropped() {
    assert!(CodeModel::parse("huge").is_err());
    assert_eq!(CodeModel::parse("medium"), Ok(CodeModel::Medium));
}

#[test]
fn small_is_pc_relative_at_every_cpu() {
    for cpu in ["68000", "68020"] {
        assert!(asm(cpu, CodeModel::Small).contains("%pc"), "{cpu}");
    }
}

/// The 68020 stayed PC-relative in the medium model, and its 16-bit
/// displacement refused a global past 32 KiB (memcpy_runtime and
/// memfuncs_runtime, -O0 sweep: ".text: a value of 70016 does not fit its
/// 2-byte field").
/// Medium reaches any offset at every cpu with `abs.l` (DEVIATE in
/// `CodeModel`): the pin's PC-relative medium at the 68020 has only a 16-bit
/// displacement and fails to link past 32 KiB.
#[test]
fn medium_is_absolute_at_every_cpu_because_the_pin_pc16_cannot_reach() {
    for cpu in ["68000", "68020"] {
        assert!(!asm(cpu, CodeModel::Medium).contains("%pc"), "{cpu}: {}", asm(cpu, CodeModel::Medium));
    }
}

#[test]
fn large_is_absolute_at_every_cpu() {
    for cpu in ["68000", "68020"] {
        assert!(!asm(cpu, CodeModel::Large).contains("%pc"), "{cpu}: {}", asm(cpu, CodeModel::Large));
    }
}

#[test]
fn binutils_assembles_the_big_array_in_the_medium_model_at_68000() {
    let Some(root) = support::oracle_root() else { return };
    let text = asm("68000", CodeModel::Medium);
    let source = support::unique_path("model-s");
    let object = support::unique_path("model-o");
    std::fs::write(&source, format!(".text\n.globl f\n{text}")).unwrap();
    let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-as"));
    command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
    let done = command.arg("-m68000").arg("-o").arg(&object).arg(&source).output().unwrap();
    assert!(done.status.success(), "{}\n{text}", String::from_utf8_lossy(&done.stderr));
}

/// The absolute form printed `move.l to, %a0`: the text of a load from `to`,
/// where the object code (`movea.l #to`) had the address. The three `*_runtime`
/// programs read the array's first bytes as a pointer and faulted at 68000.
#[test]
fn an_absolute_address_is_an_immediate_not_a_load_of_the_symbol() {
    for (cpu, model) in [("68000", CodeModel::Medium), ("68000", CodeModel::Large), ("68020", CodeModel::Large)] {
        let text = assembly_in(ADDRESS_IR, cpu_of(cpu).unwrap(), Level::O2, false, None, model).expect("compiles");
        assert!(text.contains("#to,"), "{cpu} {model:?}: {text}");
        assert!(!text.contains("move.l\tto,"), "{cpu} {model:?}: {text}");
    }
}

const FAR_IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
@from = internal global [70016 x i8] zeroinitializer, align 2
@to = internal global [70016 x i8] zeroinitializer, align 2
define i32 @f() {
  %a = getelementptr [70016 x i8], ptr @to, i32 0, i32 70000
  store volatile i8 5, ptr %a
  %b = getelementptr [70016 x i8], ptr @from, i32 0, i32 69999
  store volatile i8 3, ptr %b
  %x = load volatile i8, ptr %a
  %y = load volatile i8, ptr %b
  %s = add i8 %x, %y
  %r = zext i8 %s to i32
  ret i32 %r
}
";

/// A global 70016 B into `.bss` cannot be reached by `(d16,%pc)`: the small
/// model refuses the object ("does not fit its 2-byte field"), never truncating
/// the displacement; medium writes it at every cpu.
#[test]
fn a_displacement_past_the_field_is_refused_not_truncated() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let small = object_in(FAR_IR, cpu, Level::O0, "f", CodeModel::Small);
        assert!(
            small.as_ref().is_err_and(|error| error.contains("does not fit")),
            "{:?}",
            small.map(|bytes| bytes.len())
        );
        assert!(object_in(FAR_IR, cpu, Level::O0, "f", CodeModel::Medium).is_ok());
    }
}

/// The far arrays read back what was stored, linked and run at 68000 and 68020
/// (exit status 8).
#[test]
fn far_globals_work_in_the_medium_model_at_every_cpu() {
    let Some(root) = support::oracle_root() else { return };
    let Some(qemu) = support::qemu() else { return };
    let tool = |name: &str| {
        let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-{name}"));
        command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
        command
    };
    for cpu in ["68000", "68020"] {
        let text =
            assembly_in(FAR_IR, cpu_of(cpu).unwrap(), Level::O2, false, None, CodeModel::Medium).expect("compiles");
        let source = support::unique_path("far-s");
        let object = support::unique_path("far-o");
        let exe = support::unique_path("far-exe");
        std::fs::write(&source, format!(".text\n.globl f\n{text}")).unwrap();
        assert!(tool("as").arg(format!("-m{cpu}")).arg("-o").arg(&object).arg(&source).status().unwrap().success());
        let main = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data_rt/far_main.c");
        let linked = tool("gcc")
            .args(["-msoft-float", &format!("-m{cpu}"), "-O1", "-nostdlib", "-static", "-ffreestanding"])
            .arg(main)
            .arg(&object)
            .arg("-o")
            .arg(&exe)
            .status()
            .unwrap();
        assert!(linked.success());
        let code = support::run(&qemu, &["-cpu", &format!("m{cpu}")], &exe);
        for path in [source, object, exe] {
            std::fs::remove_file(path).ok();
        }
        assert_eq!(code, Some(8), "{cpu}");
    }
}

/// With no `-mcmodel`, a module whose globals pass 32 KiB mixed `adda.l #pages`
/// and `lea (pages+40000,%pc)`, and the object writer stopped: ".text: a value
/// of 40000 does not fit its 2-byte field" (QuickrBasic `pscr.c`, a 64000-byte
/// page buffer). `Auto` is small until the globals pass what `(d16,%pc)`
/// reaches, then medium.
#[test]
fn no_model_given_a_module_past_32_kib_of_globals_is_medium() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let object = object_in(FAR_IR, cpu, Level::O2, "f", CodeModel::Auto);
        assert!(object.is_ok(), "{:?}", object.map(|bytes| bytes.len()));
        let asm = llrm_m68k::driver::assembly_flagged(
            FAR_IR,
            cpu,
            Level::O2,
            false,
            None,
            CodeModel::Auto,
            &Default::default(),
        )
        .expect("compiles");
        assert!(!asm.contains("%pc"), "{asm}");
    }
}

#[test]
fn no_model_given_a_small_module_stays_pc_relative() {
    let cpu = cpu_of("68020").unwrap();
    let ir = FAR_IR.replace("70016", "1000").replace("69999", "999");
    let asm =
        llrm_m68k::driver::assembly_flagged(&ir, cpu, Level::O2, false, None, CodeModel::Auto, &Default::default())
            .expect("compiles");
    assert!(asm.contains("%pc"), "{asm}");
}

/// A 4-byte global, and a function of 6,000 stores (about 36 KB of code) that
/// names it twice: the globals alone are far under 32 KiB, so Auto stayed
/// small, and the `(d16,%pc)` reference to `g` was out of reach once the code
/// is counted.
fn big_function_ir() -> String {
    stores_ir(6_000)
}

/// [`big_function_ir`] with `count` stores (6 B of code each).
fn stores_ir(count: usize) -> String {
    stores_calling_ir(count, "")
}

/// [`stores_ir`] with a call to the runtime routine `routine` (none when
/// empty).
fn stores_calling_ir(
    count: usize,
    routine: &str,
) -> String {
    let stores: String =
        (0..count).map(|n| format!("  store volatile i32 {}, ptr @g, align 4\n", 100_000 + n)).collect();
    let call = if routine.is_empty() { String::new() } else { format!("  call void @{routine}()\n") };
    let declare = if routine.is_empty() { String::new() } else { format!("declare void @{routine}()\n") };
    format!(
        "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n@g = global i32 0\n\
         {declare}define void @big() {{\n{stores}{call}  ret void\n}}\n"
    )
}

#[test]
fn auto_counts_the_code_with_the_data_against_the_reach() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = big_function_ir();
        let auto = object_in(&ir, cpu, Level::Os, "big", CodeModel::Auto).expect("auto compiles");
        let medium = object_in(&ir, cpu, Level::Os, "big", CodeModel::Medium).expect("medium compiles");
        assert_eq!(auto, medium, "text and data pass 32 KiB: absolute data, as medium");
    }
}

/// `fcmp_all` at 68000 -O2 is 22.8 KB of code and 56 B of `.bss`, under the
/// 32 KiB reach, yet did not link: its soft-float routines sit between its code
/// and its `.bss` (`relocation truncated to fit: R_68K_PC16 against .bss`, 2
/// cells of the corpus). `Auto` keeps `LIBRARY_ROOM` of the reach free.
#[test]
fn auto_leaves_room_for_the_runtime_the_module_pulls() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = stores_calling_ir(3_400, "__divsi3");
        let auto = object_in(&ir, cpu, Level::Os, "big", CodeModel::Auto).expect("auto compiles");
        let medium = object_in(&ir, cpu, Level::Os, "big", CodeModel::Medium).expect("medium compiles");
        let small = object_in(&ir, cpu, Level::Os, "big", CodeModel::Small).expect("small compiles");
        assert_ne!(small, medium, "the module is big enough to tell the models apart");
        assert_eq!(auto, medium, "{cpu:?}: about 20 KB of code leaves under the room for the runtime");
    }
}

#[test]
fn auto_keeps_a_module_that_leaves_the_room_pc_relative() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = stores_ir(1_500);
        let auto = object_in(&ir, cpu, Level::Os, "big", CodeModel::Auto).expect("auto compiles");
        let small = object_in(&ir, cpu, Level::Os, "big", CodeModel::Small).expect("small compiles");
        assert_eq!(auto, small, "{cpu:?}: about 9 KB of code leaves the room");
    }
}

/// `early_exit_widths` (19,200 B of `.bss`, 0.5 KB of code, no runtime routine)
/// went absolute once `LIBRARY_ROOM` was kept for every module: 3,879,818 ->
/// 4,687,294 clocks at 68000 -O2 (+21%), 0.86 -> 1.04 of gcc. A module that
/// refers to no runtime routine pulls none, so it keeps the whole reach.
#[test]
fn auto_keeps_the_whole_reach_for_a_module_that_pulls_no_runtime() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = stores_ir(3_400);
        let auto = object_in(&ir, cpu, Level::Os, "big", CodeModel::Auto).expect("auto compiles");
        let small = object_in(&ir, cpu, Level::Os, "big", CodeModel::Small).expect("small compiles");
        assert_eq!(auto, small, "{cpu:?}: about 20 KB of code and no runtime routine stays pc-relative");
    }
}

/// Only a routine the compiler's lowering introduces (its libcall tables)
/// pulls the runtime: a call to the module's own `__`-named routine does not
/// reserve the room, and renaming a runtime routine would not change that.
#[test]
fn auto_reserves_room_for_a_libcall_not_for_a_double_underscore_name() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = stores_calling_ir(3_400, "__user_hook");
        let auto = object_in(&ir, cpu, Level::Os, "big", CodeModel::Auto).expect("auto compiles");
        let small = object_in(&ir, cpu, Level::Os, "big", CodeModel::Small).expect("small compiles");
        assert_eq!(auto, small, "{cpu:?}: a user routine is not the runtime");
    }
}

/// `plat/synth/synth.c` (97 KB of code at 68000 -O2) was built twice, 99.6 Gi
/// instructions of which half was the pc-relative build thrown away: the
/// whole backend ran for data the code could not reach. A module the size
/// table puts far past the reach (here 18 KB of code and 26 KB of data) is
/// built once, as medium.
/// `@g` and 26 KB of zeros beside it.
const PADDED_G: &str = "@g = global i32 0\n@pad = global [26000 x i8] zeroinitializer\n";

#[test]
fn auto_builds_a_module_far_past_the_reach_once() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = stores_ir(3_000).replacen("@g = global i32 0\n", PADDED_G, 1);
        let lowered = |model| {
            let before = llrm_m68k::driver::lowerings();
            let object = object_in(&ir, cpu, Level::Os, "big", model).expect("compiles");
            (object, llrm_m68k::driver::lowerings() - before)
        };
        let (auto, built) = lowered(CodeModel::Auto);
        let (medium, once) = lowered(CodeModel::Medium);
        assert_eq!(auto, medium, "{cpu:?}: absolute data");
        assert_eq!(built, once, "{cpu:?}: Auto built the function {built} times, medium {once}");
    }
}

/// The estimate is a floor on a verdict, not the verdict: a module a little
/// past what is left of the reach (the text known only once built) still
/// takes the second build.
#[test]
fn auto_still_rebuilds_a_module_the_estimate_leaves_in_doubt() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = stores_calling_ir(3_400, "__divsi3");
        let lowered = |model| {
            let before = llrm_m68k::driver::lowerings();
            let object = object_in(&ir, cpu, Level::Os, "big", model).expect("compiles");
            (object, llrm_m68k::driver::lowerings() - before)
        };
        let (auto, built) = lowered(CodeModel::Auto);
        let (_, once) = lowered(CodeModel::Small);
        assert_eq!(auto, object_in(&ir, cpu, Level::Os, "big", CodeModel::Medium).unwrap(), "{cpu:?}: absolute data");
        assert_eq!(built, 2 * once, "{cpu:?}: built {built} times, a small build is {once}");
    }
}

/// The bytes of `.text` of an ELF32 big-endian object.
fn text_size(elf: &[u8]) -> usize {
    let word = |at: usize| u32::from_be_bytes(elf[at..at + 4].try_into().unwrap()) as usize;
    let half = |at: usize| u16::from_be_bytes(elf[at..at + 2].try_into().unwrap()) as usize;
    let (table, entry, count, names) = (word(0x20), half(0x2E), half(0x30), half(0x32));
    let name_at = word(table + names * entry + 0x10);
    (0..count)
        .find_map(|n| {
            let header = table + n * entry;
            let start = name_at + word(header);
            (elf[start..].starts_with(b".text\0")).then(|| word(header + 0x14))
        })
        .unwrap_or(0)
}

/// Whatever the estimate says, Auto ends where the rule on the built object
/// puts it: small while text + data stay in what is left of the reach (all of
/// it for a module that calls no libcall, 16 KiB less for one that does),
/// else medium. The old rule, run on the small build, is the oracle; the
/// fixtures take the estimate's skip, its doubt band and the small side.
#[test]
fn auto_ends_where_the_build_rule_puts_it_whatever_the_estimate_says() {
    let padded = |stores: usize, pad: usize, routine: &str| {
        let ir = stores_calling_ir(stores, routine).replacen(
            "@g = global i32 0\n",
            &format!("@g = global i32 0\n@pad = global [{pad} x i8] zeroinitializer\n"),
            1,
        );
        (ir, 4 + pad, if routine.is_empty() { 0 } else { CodeModel::LIBRARY_ROOM })
    };
    // the module, its data and the room of the runtime it pulls
    let cases = [
        padded(1_500, 0, "__divsi3"),
        padded(3_400, 0, ""),
        padded(3_400, 0, "__divsi3"),
        padded(3_000, 26_000, ""),
        (band_ir(3_000, 17_000), 17_000, 0),
        (band_ir(3_000, 14_000), 14_000, 0),
    ];
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        for (ir, data, room) in &cases {
            let auto = object_in(ir, cpu, Level::Os, "big", CodeModel::Auto).expect("auto compiles");
            let small = object_in(ir, cpu, Level::Os, "big", CodeModel::Small).expect("small compiles");
            let medium = object_in(ir, cpu, Level::Os, "big", CodeModel::Medium).expect("medium compiles");
            let past = text_size(&small) + data > CodeModel::SMALL_REACH - room;
            let want = if past { medium } else { small };
            assert_eq!(auto, want, "{cpu:?}: {data} B of data, room {room}: past {past}");
        }
    }
}

/// A function whose trial builds run at -Os (a compare destination, a
/// join order and a multiply are each tried both ways).
const TRIAL_FN: &str = "declare i32 @ext(i32)
define i32 @h(i32 %a, i32 %b, ptr %p, ptr %q) {
entry:
  %c = icmp sgt i32 %a, %b
  br i1 %c, label %x, label %y
x:
  store i32 %a, ptr %p
  %u = load i32, ptr %q
  br label %z
y:
  store i32 %b, ptr %p
  %v = load i32, ptr %q
  %w = add i32 %v, 7
  br label %z
z:
  %m = phi i32 [%u, %x], [%w, %y]
  %s = mul i32 %m, 5
  %r = call i32 @ext(i32 %s)
  %t = add i32 %r, %a
  %k = icmp slt i32 %t, 100
  %j = zext i1 %k to i32
  %o = sub i32 %t, %j
  ret i32 %o
}
";

/// `stores` stores and `pad` bytes of data beside [`TRIAL_FN`].
fn band_ir(
    stores: usize,
    pad: usize,
) -> String {
    let global = format!("@g = global i32 0\n@pad = global [{pad} x i8] zeroinitializer\n");
    stores_ir(stores).replacen("@g = global i32 0\n", &global, 1) + TRIAL_FN
}

/// `exec.c` (20 KB of code and a trial per function) at 68000 -O1 built each
/// function 38 times: 19 trial builds for the pc-relative model, thrown away,
/// and 19 for the absolute one. A module the size table leaves in doubt is
/// measured by one build per function with no trials, and the trials run once.
#[test]
fn auto_measures_a_module_in_doubt_without_trials() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = band_ir(3_000, 17_000);
        let counted = |model| {
            let before = llrm_m68k::compile::runs().builds;
            let object = object_in(&ir, cpu, Level::Os, "big", model).expect("compiles");
            (object, llrm_m68k::compile::runs().builds - before)
        };
        let (auto, built) = counted(CodeModel::Auto);
        let (medium, once) = counted(CodeModel::Medium);
        assert!(once > 2, "{cpu:?}: premise: a trial fires ({once} builds of 2 functions)");
        assert_eq!(auto, medium, "{cpu:?}: absolute data");
        assert!(built <= once + 2, "{cpu:?}: {built} builds: the trials once ({once}), a measure per function");
    }
}

/// A module far under the reach is not measured: its one build is the one kept.
#[test]
fn auto_builds_a_module_clearly_within_the_reach_once() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let layout = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"";
        let ir = format!("{layout}\n{TRIAL_FN}");
        let counted = |model| {
            let before = llrm_m68k::compile::runs().builds;
            let object = object_in(&ir, cpu, Level::Os, "h", model).expect("compiles");
            (object, llrm_m68k::compile::runs().builds - before)
        };
        let (auto, built) = counted(CodeModel::Auto);
        let (small, once) = counted(CodeModel::Small);
        assert_eq!(auto, small, "{cpu:?}: pc-relative data");
        assert_eq!(built, once, "{cpu:?}: Auto built {built} times, small {once}");
    }
}

/// A module the estimate leaves in doubt that stays pc-relative: the measuring
/// build is the first build of each function's trials, and is not made again
/// (`operands.c` at -O1 cost 20% more to compile than before the measure, and
/// `control.c` 17%, for an object the measure did not change).
#[test]
fn auto_does_not_build_a_measured_module_that_stays_small_twice() {
    for cpu in ["68000", "68020"] {
        let cpu = cpu_of(cpu).unwrap();
        let ir = band_ir(2_500, 4_000);
        let counted = |model| {
            let before = llrm_m68k::compile::runs().builds;
            let object = object_in(&ir, cpu, Level::Os, "big", model).expect("compiles");
            (object, llrm_m68k::compile::runs().builds - before)
        };
        let (auto, built) = counted(CodeModel::Auto);
        let (small, once) = counted(CodeModel::Small);
        assert_eq!(auto, small, "{cpu:?}: pc-relative data");
        assert_eq!(built, once, "{cpu:?}: Auto built {built} times, small {once}");
    }
}
