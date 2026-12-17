# llrm -- Low Level Real Machine

`llrm` is a compiler suite that aims at GCC/LLVM-quality code, from 16-bit real-mode DOS to x86-64, arm64, m68k, 6502, z80 and WebAssembly. QuickBASIC-family source, Nib and BC-built objects raise to one SSA IR (MIR), and C comes from clang as LLVM IR. One optimizer and one backend per target write the object. The optimizer and backend are translated from LLVM at one pinned commit ([`toolchain/clang/pin`](toolchain/clang/pin)), in LLVM's order ([target architecture](docs/architecture/target-architecture.md)). For people who build llrm, use its compilers or work on it; documentation starts at [docs](docs/readme.md), and [comparison](docs/comparison/readme.md) sets its output beside other compilers'.

![llrm pipeline: source frontends and BC objects raise to MIR; one target-neutral optimizer; one backend per target writes the object](docs/architecture/pipeline.svg)

MIR passes are machine-independent; only lowering, allocation and peephole see registers or instructions
([the MIR boundary](docs/architecture/split.md)). The goal is output within 1.5x of a hand-derived modern-compiler
listing for every suite program, and compile time within 1.5x of clang's;
[measurement](docs/working/measurement/readme.md) says how each is measured.

## Programs

Each is built from `src/bin`, except the per-target backends, which come from their targets' crates. `llrm-qb` is the default `cargo run` target.

| Program | Does |
|---|---|
| `llrm-qb` | QuickBASIC-family source (QB 4.5, QBasic 1.1, PDS 7.1, VBDOS, QuickrBASIC) to an object, for x86 at 16, 32 and 64 bits, or with `--arm64=linux\|darwin` or `--wasm32`; see [the dialects](docs/frontends/qb/dialects.md) |
| `llrm-cc` | A `cc`-compatible driver: C through the pinned clang, then the target's backend, to an object or an executable; see [C through clang](docs/frontends/c/clang-route.md) |
| `llrm-llc` | LLVM IR text to an object for the x86 targets, the backend `llrm-cc` runs after clang: `llrm-llc [-O2] [-m64] [-S] [-o OUT] FILE.ll` |
| `llrm-arm64-llc`, `llrm-m68k-llc`, `llrm-z80-llc`, `llrm-6502-llc`, `llrm-wasm-llc` | The same for each other target; `llrm-cc` picks the one its target row names |
| `llrm-nib` | Nib, llrm's own language, to an object; see [the language](docs/frontends/nib/readme.md) |
| `llrm-omf` | A small input route: objects written by QuickBASIC's BC, raised to MIR and compiled afresh for x86 real mode; see [BC objects](docs/frontends/bc.md) |
| `llrm-mir` | Reads and verifies MIR text and writes it back; `--run [--entry NAME] [--fuel N]` runs `@main` on the interpreter; `--ivs` prints each innermost loop's induction-variable count; the other modes are listed at the top of `src/bin/llrm-mir.rs` |
| `llrm-pass` | Runs one MIR pass once on each function of a MIR file and writes the module back: `llrm-pass [-On] PASS FILE`; `--order PASS@SLOT` runs one slot of LLVM's order |
| `llrm-run` | Runs a Nib module's entry on the host HIR interpreter: `llrm-run [-m16\|-m32] SOURCE.nib [ENTRY] [INTEGER...]` |
| `nibfront` | Nib's front end alone: `--tokens`, `--syntax`, or `--declare h\|bi\|inc` for C, QuickBASIC and assembler declarations of a module |
| `nib-lsp` | Nib's language server; see [the server](docs/frontends/nib/lsp.md) |

On the DOS targets floating point is native x87, so a coprocessor is required. The crates behind these programs are in
[crates](docs/reference/crates.md).

## Targets

| Target | What it is | Crate |
|---|---|---|
| `x86-m16` | 16-bit real-mode DOS, far calls, 386+ instructions under prefixes; OMF objects | [`llrm-x86-m16`](crates/target/llrm-x86-m16) |
| `x86-m32` | Flat 32-bit, DOS under DOS/32A; OMF objects | [`llrm-x86-m32`](crates/target/llrm-x86-m32) |
| `x86-m64` | x86-64, ELF objects; `llrm-cc`'s default target; see [the spike](docs/architecture/x86-64-spike.md) | [`llrm-x86-m64`](crates/target/llrm-x86-m64) |
| `arm64` | arm64, ELF on Linux and Mach-O on macOS; see [parity with the pin](crates/target/llrm-arm64/PARITY.md) | [`llrm-arm64`](crates/target/llrm-arm64) |
| `m68k` | 68000 to 68060, ELF on Linux; see [parity with the pin](crates/target/llrm-m68k/PARITY.md) | [`llrm-m68k`](crates/target/llrm-m68k) |
| `6502` | 6502 and 65C02, ca65 assembly text for sim65 and cc65 | [`llrm-6502`](crates/target/llrm-6502) |
| `z80` | Z80, sdasz80 assembly text | [`llrm-z80`](crates/target/llrm-z80) |
| `wasm32` | WebAssembly with 32-bit linear memory, a freestanding object for `wasm-ld`; see [the libc plan](docs/working/wasm-libc-plan.md) | [`llrm-wasm`](crates/target/llrm-wasm) |

The x86 targets are described in [targets](docs/machine/targets.md), their calling conventions in [abi](docs/abi/readme.md), and the `llrm-cc` rows of every target in [targets.toml](crates/driver/llrm-cc/targets.toml). [QuickrBASIC bars](docs/working/qb-bars.md) sets the QuickrBASIC product's modules beside gcc and clang, per target and level.

## Build

```sh
cargo build --release --workspace --bins
```

The default feature `toolchain` bootstraps what the tests need:

| Feature | Builds |
|---|---|
| `jw` | `jwasm` and `jwlink` |
| `dosrun` | the headless DOSBox-X the DOS tests run on |

Their binaries land in `target/<profile>`. Sources are cloned under `$XDG_CACHE_HOME/llrm` (`~/.cache/llrm` when
unset), one tree per pinned commit, made whole or not at all, so worktrees and parallel builds share them safely.
The scripts need a Unix host. Without default features the build bootstraps nothing. `gcc-gpl` adds gcc-derived
estimates under GPL-3.0-or-later and is off by default.

`llrm-cc` needs a clang. `sh toolchain/clangbuild.sh pin` builds the pinned one and prints its directory;
`LLRM_PIN_CLANG` names its `bin/clang`. The m16 and m68k rows need the patched clangs `clangbuild.sh m16` and `m68k`
build, named by `LLRM_CLANG_M16` and `LLRM_CLANG_M68K`; the wasm32 row takes a clang with the WebAssembly target in
`LLRM_CLANG_WASM`.

On Debian or Ubuntu the toolchain needs:

```sh
sudo apt install build-essential git autoconf automake libtool libpng-dev libpcap-dev libncurses-dev
```

The Rust toolchain is pinned by `rust-toolchain.toml`. Python tools run through `uv`; see
[the tools](docs/reference/tools.md).

## Use

```sh
target/release/llrm-qb PROGRAM.BAS --dialect qb45 --runtime qb45 -o PROGRAM.OBJ
target/release/llrm-cc --target=x86_16-dos-rp3 -O2 -c program.c -o PROGRAM.OBJ
target/release/llrm-cc -O2 program.c -o program
target/release/llrm-nib program.nib -o PROGRAM.OBJ
target/release/llrm-omf MAIN.OBJ DRAW.OBJ -o build/optimized -march=i486
```

`llrm-qb`'s default runtime is llrm's own; `--runtime qb45|pds71|vbdos` selects a Microsoft one, and the default
dialect is `vbdos`. `llrm-cc --target=NAME` names a row of `targets.toml`, `x86_64-linux` by default; the `-O` level
and `-f[no-]unroll-loops` are its own and everything else is clang's. `llrm-omf` takes every object of a program in
LINK order, ignores `.LIB` arguments, writes `-o` as the object (one input) or a directory (several), and writes
nothing unless every object succeeds.

`llrm-qb`, `llrm-nib`, `llrm-llc` and `llrm-omf` share gcc-named options:

| Option | Does |
|---|---|
| `-O0` `-O1` `-O2` `-O3` `-Omax` `-Os` `-Oz` `-Og` | Optimization level; `-O2` is the default. What each level turns on: [levels](docs/reference/levels.md) |
| `-f[no-]PASS` | One pass on or off by gcc's name, for example `unroll-loops`, `inline-functions`, `strength-reduce`, `gcse`, `tree-dse`; the names are the `PASSES` table in `crates/codegen/llrm-codegen/src/driver/flags.rs` |
| `-march=CPU`, `-mtune=CPU` | The processor, gcc's name for it, for example `i486`, `pentium` or `core2` |
| `-m16`, `-m32`, `-m64` | The x86 target; `-fobject-format=omf\|elf\|macho\|coff` its object format |
| `-mabi=ABI` | The calling convention, where a target has several; see [selection](docs/abi/selection.md) |
| `-fsanitize=CHECKS`, `-ftrapv`, `-fwrapv` | Run-time checks: `bounds`, `integer-divide-by-zero`, `signed-integer-overflow`, `stack`, or `undefined` (the first three); see [semantic switches](docs/reference/semantics/readme.md) |
| `-g` | Debug information; see [formats](docs/formats/readme.md) |
| `-S` | Writes the assembly listing instead of an object |
| `--dump DIR` | Writes every stage to `DIR`, for diffing; `llrm-qb`, `llrm-nib`, `llrm-cc` and `llrm-llc` take it, and `LLRM_MIR_STAGES=DIR` does the same for any of them |

`llrm-qb --runtime-frames` calls the runtime's frame entry and exit in every procedure, so its frame chain, stack check
and event poll are there to debug against. `--own-frames` is accepted and does nothing.

## Example

One loop in three languages: a dot product of two `int` arrays, returned as a
`long`. The sources are in [examples/dot](examples/dot); each listing is what `-S`
prints for an i486, and the comments are added by hand.

C, `llrm-cc --target=x86_16-dos-rp3 -O2 dot.c -S` (medium model, regparm3; `LLRM_CLANG_M16` names the i8086 clang that `tools/build-clang-m16.sh` builds):

```c
long dot(const int *a, const int *b, int n)
{
    long total = 0;
    int i;
    for (i = 0; i < n; i++)
        total += (long)a[i] * b[i];
    return total;
}
```

```asm
_dot@3 proc far
L0_1:
    test cx, cx                   ; a is in ax, b in dx, n in cx (regparm3)
    jle L0_2_1                    ; [header copy] one guard for n <= 0, ahead of the prologue
L0_2:
    push bp                       ; a frame pointer: nothing is addressed through it
    mov bp, sp
    push si                       ; si and di are callee-saved
    push di
    mov si, dx                    ; si = b: only bx, si, di and bp address
    mov di, ax                    ; di = a
    add cx, cx                    ; cx = 2n, the byte length of each array
    mov bx, cx
    neg bx                        ; [one induction variable] bx = -2n is the counter and the offset
    add si, cx                    ; [biased] b + 2n, so b[i] is at [bx+si]
    add di, cx                    ; [biased] a + 2n, so a[i] is at [bx+di]
    xor eax, eax                  ; total = 0
L0_3:
    movsx ecx, word ptr [bx+di]   ; a[i], sign-extended to 32 bits
    movsx edx, word ptr [bx+si]   ; b[i]
    imul edx, ecx                 ; (long)a[i] * b[i]: a 32-bit multiply, no runtime helper
    add eax, edx                  ; total += product
    add bx, 2                     ; step one int; [flag reuse] its flags end the loop at 0
    jne L0_3
L0_4:
    pop di
    pop si
    pop bp                        ; the long is already in eax: it returns there
    retf
L0_2_1:
    xor eax, eax                  ; n <= 0: no saved registers were touched
    retf
_dot@3 endp
```

Nib, `llrm-nib dot.nib --entry dot -march=i486 -S`:

```
fn dot(a: &[i16], b: &[i16]) -> i32:
    let mut total: i32 = 0
    for (x, y) in zip(a, b):
        total += i32(x) * i32(y)
    return total
```

```asm
_dot proc far
    push bp
    mov bp, sp
    push si
    push di
L0_1:
    mov si, ax                        ; ax, cx = len(a), len(b), promoted out of the descriptors
    cmp ax, cx
    jb L0_7
L0_6:
    mov si, cx
L0_7:
    test si, si                       ; si = min(len(a), len(b)): zip stops at the shorter
    je L0_2_1                         ; nothing to pair: the result is 0
L0_2:
    mov dx, word ptr [bp+8]           ; a's data segment
    mov cx, si                        ; cx counts from -n up to 0
    neg cx
    add si, si                        ; si = 2n, the byte length
    mov di, word ptr [bp+6]           ; a's data offset
    add di, si                        ; di = the end of a's n elements
    mov es, dx
    add si, word ptr [bp+12]          ; si = the end of b's n elements
    mov fs, word ptr [bp+14]          ; fs = b's data segment
    xor eax, eax                      ; total = 0
L0_4:
    lea bx, [ecx+ecx]                 ; bx = 2 * (i - n), negative
    movsx edx, word ptr es:[bx+di]    ; a[i]
    movsx ebx, word ptr fs:[bx+si]    ; b[i]
    imul ebx, edx
    add eax, ebx                      ; total += the product
    inc cx
    jne L0_4                          ; until cx reaches 0
    jmp L0_3
L0_2_1:
    xor eax, eax                      ; the result of an empty zip
L0_3:
    pop di
    pop si
    pop bp
    retf
_dot endp
```

A Nib slice is a six-byte descriptor on the stack (length, far data pointer); the lengths also arrive promoted
in `ax` and `cx`. `zip` pairs the elements until the shorter slice ends, so there is no `n`, and no index to check:
`cx` runs from -n up to 0 and both arrays are addressed from their ends.
Indexing, `a[i]`, checks every access and calls `N$EBND` on a bad one.

BASIC, `llrm-qb dot.bas --dialect pds71 --runtime qb45 -march=i486 -Omax --whole-program -fno-inline=DOT -S` (DOT is called once, and would go into its caller):

```basic
DECLARE FUNCTION Min% (BYVAL x AS INTEGER, BYVAL y AS INTEGER)
DECLARE FUNCTION Dot& (a() AS INTEGER, b() AS INTEGER)

n = 9: m = 7
REDIM p(n) AS INTEGER, q(m) AS INTEGER
PRINT Dot&(p(), q())

FUNCTION Min% (BYVAL x AS INTEGER, BYVAL y AS INTEGER)
    IF x < y THEN Min% = x ELSE Min% = y
END FUNCTION

FUNCTION Dot& (a() AS INTEGER, b() AS INTEGER)
    DIM total AS LONG, i AS INTEGER
    FOR i = 0 TO Min%(UBOUND(a), UBOUND(b))
        total = total + CLNG(a(i)) * b(i)
    NEXT
    Dot& = total
END FUNCTION
```

```asm
DOT proc near
L1_1:
    mov ax, word ptr P%+14        ; ax = P's element count
    mov cx, ax
    dec cx                        ; cx = UBOUND(a)
    mov bx, word ptr Q%+14        ; bx = Q's element count
    lea dx, [bx-1]                ; dx = UBOUND(b)
    cmp cx, dx
    jl L1_11
L1_10:
    mov cx, dx
L1_11:                            ; cx = Min%(UBOUND(a), UBOUND(b)), inlined
    test cx, cx
    js L1_2_1                     ; the loop would not run: return 0
L1_2:
    push si                       ; no frame, only the callee-saved registers
    push di
    mov di, word ptr P%+10        ; di = a's data offset
    mov si, word ptr Q%+10        ; si = b's data offset
    dec bx
    dec ax
    cmp bx, ax
    jl L1_25
L1_24:
    mov bx, ax
L1_25:                            ; bx = the same minimum again
    mov es, word ptr P%+2         ; es = a's segment
    mov fs, word ptr Q%+2         ; fs = b's segment
    mov cx, -1
    sub cx, bx                    ; cx = -(min + 1), the negated count
    add bx, bx
    lea si, [bx+si+2]             ; [biased] the end of b
    lea di, [bx+di+2]             ; [biased] the end of a
    xor eax, eax                  ; total = 0
L1_3:
    lea bx, [ecx+ecx]             ; the byte offset, negative
    movsx edx, word ptr es:[bx+di]  ; a(i)
    movsx ebx, word ptr fs:[bx+si]  ; b(i)
    imul ebx, edx
    add eax, ebx                  ; total += product
    inc cx                        ; [flag reuse] its flags end the loop at 0
    jne L1_3
L1_4:
    shld edx, eax, 16             ; the long returns in DX:AX
    pop di
    pop si
    ret
L1_2_1:
    xor eax, eax
    shld edx, eax, 16
    ret
DOT endp
```

An array is a descriptor: its segment goes in `es` or `fs` before the loop.
`UBOUND` is two loads and a decrement: the rank is the declaration's, so the count's
slot is fixed, and nothing tests that the array is allocated, as BC does not without
`/D`. `-fsanitize=bounds` brings the test and the cold `B$UBND` call back, except
where every caller passes an array a `DIM` or `REDIM` dominates, as here. Where a
procedure's own `DIM` or `REDIM` states a bound, `UBOUND` is that value and reads nothing.
`DOT` has no frame, not even the runtime's `B$ENRA` and `B$EXSA`: it saves `si` and `di` and returns.
`Min%` takes its arguments `BYVAL` and the build is `--whole-program`, which is what
lets the inliner take it; by reference it stays a call
([#114](https://github.com/ali-mosavian/llrm/issues/114)).

C and BASIC compile to a reduced loop. Loop strength reduction
([#98](https://github.com/ali-mosavian/llrm/issues/98)) biases each array's base to
its end, so one counter, running up to zero, indexes both arrays and its flags end
the loop. C's counter is the byte offset: six instructions. BASIC's counts elements,
so a `lea` doubles it on each pass: seven. The product is a 32-bit `imul` in `eax`,
without a runtime call.

Nib's loop is not reduced. It indexes from 1, tests both lengths, spills `total` and
reloads each array's data offset on every pass: fifteen instructions in two blocks.

## Validate

```sh
cargo test --release <name>
uv run --project tools python tools/loops/run.py --quick
```

The second command runs the loop corpus: one loop program per case, emitted as C, QuickBASIC and Nib and checked
against an independent oracle and against hand-derived quality bounds. [Testing](docs/working/testing.md) has the
rest; [debugging](docs/working/debugging.md) finds a miscompile in a running DOS program.

Format with `tools/fmt.sh`.
