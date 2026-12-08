//! A call of code this module does not define may change ES, FS and GS. The DAG
//! selector kept a far pointer's segment in FS across a callback and stored
//! through whatever the callee left there: a picked-up item was still drawn.
//! Needs the pinned clang (`LLRM_PIN_CLANG`) and the Open Watcom headers
//! (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// `touch` keeps two far things over two calls: through pointers it is given,
/// or by name.
fn source(through_pointers: bool) -> String {
    let (declared, parameters) = if through_pointers {
        ("", "void (*note)(int), int (*take)(struct thing far *)")
    } else {
        ("void note(int);\nint take(struct thing far *);\n", "void")
    };
    format!(
        "struct thing {{ int kind; int a, b, c; float x, y; int gone; }};
extern struct thing far *things, far *others;
extern int count;
{declared}void touch({parameters}) {{
    int i;
    for (i = 0; i < count; i++) {{
        struct thing far *t = &things[i];
        struct thing far *o = &others[i];
        if (t->gone) continue;
        if (!take(t)) continue;
        note(o->kind);
        t->gone = -1;
        o->gone = -1;
    }}
}}
"
    )
}

/// Whether `line` puts a value of its own in `segment`.
fn loads(
    line: &str,
    segment: &str,
) -> bool {
    line.starts_with(&format!("mov {segment},"))
        || line.starts_with(&format!("l{segment} "))
        || line == format!("pop {segment}")
}

#[test]
fn a_segment_is_loaded_again_after_a_call() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    for (level, through_pointers) in ["-O1", "-O2", "-Os"].into_iter().flat_map(|level| [(level, true), (level, false)])
    {
        let dir = scratch::dir(&format!("m16callseg{level}{through_pointers}"));
        std::fs::write(dir.join("d.c"), source(through_pointers)).unwrap();
        let run = tools::cc("x86_16-wat")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-S", "-o"])
            .arg(dir.join("d.s"))
            .arg(dir.join("d.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(dir.join("d.s")).unwrap();
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        // The premise: two calls, and the things reached through segment
        // registers.
        assert_eq!(lines.iter().filter(|line| line.starts_with("call ")).count(), 2, "{level}:\n{text}");
        assert!(text.contains("s:["), "{level}:\n{text}");
        for segment in ["es", "fs", "gs"] {
            let mut lost = false;
            for line in &lines {
                if line.starts_with("call ") {
                    lost = true;
                } else if loads(line, segment) {
                    lost = false;
                } else {
                    let read = line.contains(&format!("{segment}:")) || *line == format!("push {segment}");
                    assert!(
                        !(lost && read),
                        "{level} through_pointers={through_pointers}: `{line}` reads {segment} as a call left it:\n{text}"
                    );
                }
            }
        }
    }
}
