//! `x ? -1 : 0` in a function that spills was `neg ecx; sbb dword ptr [slot],
//! eax` at m32 and m16 (-O1/-O2, and -Os at the Watcom rows): `sbb v, v` has
//! both reads undef after ProcessImplicitDefs, the spiller folded the
//! destination into a cell nothing wrote, and the source was any register. QB's
//! `gd_put` made a garbage flip mask from it (SCREEN 13 PUT PRESET, OR and XOR
//! drew garbage at m32).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "typedef unsigned char u8; typedef FLIP flip_t;
extern int kind; extern unsigned pitch; extern u8 *screen;
extern void run(u8 *to, const u8 *from, unsigned count, flip_t flip);
extern void move(u8 *to, const u8 *from, unsigned count);
extern void other(unsigned a, unsigned b, unsigned c, unsigned d, unsigned e);
void put(unsigned x, unsigned y, unsigned width, unsigned rows, const u8 *in, unsigned operation, unsigned invert)
{
    unsigned row;
    if (kind == 1) {
        for (row = 0; row < rows; row++, in += width) {
            if (operation == 0 && !invert)
                move(screen + pitch * (y + row) + x, in, width);
            else
                run(screen + pitch * (y + row) + x, in, width, invert ? (flip_t)-1 : 0);
        }
    } else {
        unsigned bits = kind == 2 ? 2 : 1, total = width * bits, bytes = (total + 7) >> 3, shift = x * bits & 7;
        other(rows, bytes, shift, kind != 0, invert ? 4 : operation);
    }
}
";

const WIDTHS: [&str; 4] = ["unsigned char", "unsigned short", "unsigned int", "unsigned long long"];

#[test]
fn an_sbb_of_one_undef_register_is_never_a_memory_operand() {
    for (target, level, abi) in [
        ("x86_32-linux", "-O2", ""),
        ("x86_32-linux", "-O1", ""),
        ("x86_32-wat", "-Os", "-mabi=watcom"),
        ("x86_16-wat", "-O2", "-mabi=watcom"),
        ("x86_16-wat", "-O1", "-mabi=watcom"),
        ("x86_64-linux", "-O2", ""),
    ] {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir("sbbundef");
        for width in WIDTHS {
            std::fs::write(dir.join("c.c"), SOURCE.replace("FLIP", width)).unwrap();
            let mut cc = tools::cc(target);
            cc.args([level, "-w", "-S", "-o"]).arg(dir.join("c.s")).arg(dir.join("c.c"));
            if !abi.is_empty() {
                cc.arg(abi);
            }
            let run = cc.output().unwrap();
            assert!(run.status.success(), "{target} {level} {width}: {}", String::from_utf8_lossy(&run.stderr));
            let listing = std::fs::read_to_string(dir.join("c.s")).unwrap();
            // An `sbb [slot], reg` is right where the slot was stored in the
            // same block (`mov [slot], 0`: the zero it subtracts
            // from).
            let lines: Vec<&str> = listing.lines().map(str::trim).collect();
            let bad = (0..lines.len())
                .filter(|&at| lines[at].starts_with("sbb ") && lines[at].contains(" ptr ["))
                .filter(|&at| {
                    let slot = &lines[at][lines[at].find('[').unwrap()..=lines[at].find(']').unwrap()];
                    let mut block = lines[..at].iter().rev().take_while(|line| !line.ends_with(':'));
                    !block.any(|line| line.starts_with("mov ") && line.contains(&format!("{slot},")))
                })
                .map(|at| lines[at])
                .collect::<Vec<_>>();
            assert!(bad.is_empty(), "{target} {level} {width}: sbb into a cell nothing wrote: {bad:?}\n{listing}");
        }
    }
}
