//! A constant fill within the pin's `MaxStoresPerMemsetOptSize` of 8 dwords
//! stays stores at -Os. A retired m32 byte rule made it `rep stosd` where that
//! was shorter: 28 bytes of lru's `lhead`/`ltail` init (201 clk against
//! clang's 143), then 32 zero bytes, which the pin writes as eight stores.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

fn listing(
    name: &str,
    source: &str,
) -> String {
    let dir = scratch::dir(name);
    std::fs::write(dir.join("c.c"), source).unwrap();
    let run = tools::cc("x86_32-linux")
        .args(["-m32", "-march=i486", "-Os", "--isel=dag", "-w", "-S", "-o"])
        .arg(dir.join("c.s"))
        .arg(dir.join("c.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("c.s")).unwrap()
}

#[test]
fn test_m32_dag_os_a_fill_within_the_store_limit_is_stores_not_rep_stos() {
    let listing = listing(
        "os-fill7",
        "struct S { int a; int b[7]; } __attribute__((aligned(4)));\nstruct S s;\n\
         void f(void) { __builtin_memset(s.b, 0xff, 28); }\n",
    );
    assert!(!listing.contains("rep stos"), "expected seven stores:\n{listing}");
}

#[test]
fn test_m32_dag_os_a_zero_fill_of_eight_dwords_is_stores_not_rep_stos() {
    let listing = listing("os-fill8", "double g[4];\nvoid f(void) { __builtin_memset(g, 0, 32); }\n");
    assert!(!listing.contains("rep stos"), "expected stores:\n{listing}");
}
