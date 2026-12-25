//! What two threads of a host share: the dirty-line protocol of the video
//! (runtime/qb/dev/host/video.h) under a writer and a presenter,
//! tests/qbhost/dirty_stress.c, and the key queue (runtime/qb/dev/host/keys.h)
//! under a typist and the program, tests/qbhost/keys_stress.c. Plain and under
//! ThreadSanitizer. The weak-memory case is arm64 hardware (the Mac
//! session runs this file; qemu on an x86 host orders memory strongly and
//! cannot show a tear).

use std::path::Path;
use std::process::Command;

/// `program` with the soft data limit raised to the hard one: `prlimit
/// --data=unlimited` raises the hard limit too, which a runner with a finite
/// hard limit refuses ("Operation not permitted") before the program starts.
fn uncapped(program: &Path) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg("ulimit -Sd \"$(ulimit -Hd)\"; exec \"$0\"").arg(program);
    command
}

fn stress(
    program: &str,
    sanitize: Option<&str>,
) {
    stress_under(program, sanitize, None);
}

/// With `hard`, the whole run sits under a finite hard data limit of that many
/// bytes, as the gate's runners are.
fn stress_under(
    program: &str,
    sanitize: Option<&str>,
    hard: Option<&str>,
) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::temp_dir().join(format!(
        "{program}_{}_{}_{}",
        sanitize.unwrap_or("plain"),
        hard.map_or("soft", |_| "hard"),
        std::process::id()
    ));
    let mut build = Command::new("cc");
    build.args(["-std=gnu11", "-w", "-g", "-pthread", "-D__cdecl="]);
    if let Some(kind) = sanitize {
        build.arg(format!("-fsanitize={kind}"));
    }
    for include in [
        "runtime/qb/dev",
        "runtime/qb/dev/headless",
        "runtime/qb/dev/sdl",
        "runtime/qb/dev/host",
        "runtime/shared/posix",
        "runtime/qb",
        "runtime/qb/posix",
    ] {
        build.arg("-I").arg(root.join(include));
    }
    for source in [
        &format!("tests/qbhost/{program}.c"),
        "runtime/qb/dev/headless/headless.c",
        "runtime/qb/dev/host/video.c",
        "runtime/qb/dev/host/vgadata.c",
        "runtime/qb/dev/host/tick.c",
        "runtime/qb/dev/host/keys.c",
        "runtime/shared/posix/os.c",
    ] {
        build.arg(root.join(source));
    }
    build.arg("-o").arg(&out);
    let built = build.output().expect("cc runs");
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let mut run = match hard {
        Some(bytes) => {
            let mut wrapped = Command::new("prlimit");
            wrapped.arg(format!("--data={bytes}:{bytes}")).arg("--").arg("sh").arg("-c");
            wrapped.arg("ulimit -Sd \"$(ulimit -Hd)\"; exec \"$0\"").arg(&out);
            wrapped
        }
        None => uncapped(&out),
    };
    let done = run.env("TSAN_OPTIONS", "halt_on_error=1").output().expect("the program runs");
    std::fs::remove_file(&out).ok();
    let printed = String::from_utf8_lossy(&done.stdout).into_owned();
    assert!(done.status.success(), "{printed}{}", String::from_utf8_lossy(&done.stderr));
    assert_eq!(printed.trim(), "ok");
}

#[test]
fn the_presenter_never_sees_a_torn_line() {
    stress("dirty_stress", None);
}

#[test]
fn the_dirty_line_protocol_is_race_free_under_thread_sanitizer() {
    stress("dirty_stress", Some("thread"));
}

/// The headless keyboard counted a key before it stored it: a program that
/// looked in between read a 0, so a typed INPUT of -0.0001 came in as -0.001,
/// about once in 1,500 runs.
#[test]
fn a_program_reads_every_key_typed_on_another_thread() {
    stress("keys_stress", None);
}

#[test]
fn the_key_queue_is_race_free_under_thread_sanitizer() {
    stress("keys_stress", Some("thread"));
}

/// The old `prlimit --data=unlimited` wrapper died with "failed to set the DATA
/// resource limit: Operation not permitted" under any finite hard data limit,
/// so qb_dirty was red on every runner that has one.
#[test]
fn the_presenter_never_sees_a_torn_line_under_a_finite_hard_data_limit() {
    stress_under("dirty_stress", None, Some("8000000000"));
}
