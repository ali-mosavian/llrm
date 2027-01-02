> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/globaldce.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/globaldce.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/globaldce.rs sha256:d0510f71e00f8c893a5ae256b8b85afe646cc4cdecca674cba063f7f6ec6f11e -->

# globaldce

Delete the module's own bodies and variables that nothing live names.

## How it works
A definition is a root when it is not deletable: a declaration, a global
with external linkage, one the program exports (an entry point), or one the
object's layout holds (`!llrm.kept`). Only internal and private definitions
can be deleted, since no other module can name them.

Liveness is a worklist from the roots. A live variable makes live every
global its initializer names; a live function makes live every global named
by its constant operands and its personality. Names are found through
constant expressions (`globalsaa::embedded`), and a name in one module also
makes live the definition the program resolves it to in another.

```mermaid
%%{init: {'theme':'base','themeVariables':{'fontFamily':'Segoe UI, Helvetica Neue, Arial, DejaVu Sans, sans-serif','fontSize':'15px','primaryColor':'#475569','primaryTextColor':'#ffffff','primaryBorderColor':'#334155','lineColor':'#64748b','secondaryColor':'#475569','tertiaryColor':'transparent','clusterBkg':'transparent','clusterBorder':'#64748b','edgeLabelBackground':'#334155','textColor':'#64748b','titleColor':'#64748b'},'flowchart':{'curve':'basis','nodeSpacing':38,'rankSpacing':52,'padding':16,'wrappingWidth':360,'htmlLabels':true,'useMaxWidth':true}}}%%
flowchart LR
  classDef src fill:#2563eb,stroke:#1e40af,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
  classDef opt fill:#ea580c,stroke:#9a3412,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
  classDef warn fill:#dc2626,stroke:#991b1b,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
  linkStyle default stroke:#64748b,stroke-width:2.2px
  r["<b>roots</b><br/><small>declarations, exported, kept</small>"]:::src
  l["<b>live</b>"]:::opt
  m["<b>more live</b>"]:::opt
  d["<b>internal definitions</b><br/><small>not reached: deleted</small>"]:::warn
  r --> l
  l -->|"initializer, operands,<br/>personality name"| m
```

*Liveness from the roots*

A declaration is never deleted: naming one asks the linker for it.

`Remove` renumbers the module's globals. `Empty` does not: it leaves a dead
one as a declaration with no name, which a later `Remove` deletes. The
program analyses are invalidated by both.

## Example
Before, with `@entered` in `!llrm.entries` and `@kept` in `!llrm.kept`:

```mir
@table = internal global [2 x i16] [i16 1, i16 2]
@unused = internal global i16 7
@kept = internal global i16 9
declare i16 @outside()

define internal i16 @helper() {
b:
  %v = load i16, ptr @table
  ret i16 %v
}

define internal i16 @orphan() {
b:
  %v = load i16, ptr @unused
  %w = call i16 @outside()
  ret i16 %v
}

; ... @entered, and @f which calls @helper
```

After:

```mir
@table = internal global [2 x i16] [i16 1, i16 2]
@kept = internal global i16 9

declare i16 @outside()

define internal i16 @helper() {
b:
  %v = load i16, ptr @table
  ret i16 %v
}

; ... @entered and @f unchanged
```

`@orphan` and the `@unused` it alone reads are deleted; the declaration
stays.

From unit test `test_what_nothing_live_names_is_deleted` in
`globaldce_tests.rs`.

## Runs
Twice, as a program pass: after the interprocedural step, so the bodies that
inlining made unreachable are not worked on, and before selection. The first
is `Empty` where the compile keeps its runs for another build of the module
(`crate::reuse`), else `Remove`. Not run at -O0.

## See also
LLVM's GlobalDCE.
