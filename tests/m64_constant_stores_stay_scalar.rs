//! At m64 the backend widens adjacent stores, as the pin does; the mid-end does
//! not.

mod common;

const SOURCE: &str = "typedef struct Fault Fault;
typedef struct { unsigned char code, dg; unsigned at, line; const char *other; unsigned len; unsigned short user; const unsigned char *op; } Failure;
struct Fault { void (*raise)(Fault *, const Failure *); };
[[noreturn]] static inline void fault_raise(Fault *const f, const Failure e) { f->raise(f, &e); __builtin_unreachable(); }
void fault_qberr(Fault *f, unsigned short qb) { fault_raise(f, (Failure){ .code = 35, .at = ~0u, .line = ~0u, .user = qb }); }
";

fn listing(level: &str) -> String {
    let scratch = tempfile::tempdir().unwrap();
    let directory = scratch.path();
    std::fs::write(directory.join("a.c"), SOURCE).unwrap();
    let output = common::cc::llrm_c()
        .current_dir(directory)
        .args(["-m64", "-std=c23", level, "-S", "-o", "a.s", "a.c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::read_to_string(directory.join("a.s")).unwrap()
}

/// QB `fault_qberr` at m64 -O2 had its constant fields made one 16-byte vector
/// store by the mid-end (`movaps` from a constant, a 56 B frame, QB m64 -O2
/// +158 B). The pin's `clang -target x86_64-linux-gnu -std=c23 -O2 -S` keeps a
/// 40 B frame and scalar stores (`movl $35, (%rsp)`, `movq $-1, 4(%rsp)`).
#[test]
fn constant_fields_of_a_struct_are_scalar_stores_not_a_vector_constant_at_m64() {
    for level in ["-O2", "-O3"] {
        let text = listing(level);
        assert!(!text.contains("movaps") && text.contains("sub rsp, 40"), "{level}: {text}");
    }
}
