// RUN: llrm-cc %s -mabi=regparm3 -m16 -march=i386 -Os --isel=dag -S -o /dev/stdout
// Two compares joined by `||` at -Os were merged into one condition: `setbe`, `setae`, a logic op and one branch, in byte registers the 16-bit
// target has few of (bench sieve/bas +12% clocks, corpus -Os +0.34%). They stay two compare-and-branch pairs (DEVIATE SD103). The pin's GE/LE canonicalization (#6887) turns `b < 3` into `b <= 2`.
// CHECK-LABEL: _f@3 proc
// CHECK-NOT: set
// CHECK: cmp al, 5
// CHECK-NEXT: ja
// The call falls through since Ext-TSP orders the blocks (EXT-TSP-SIZE), so the second branch leaves for the return; 15 B either way.
// CHECK: cmp dl, 2
// CHECK-NEXT: ja
// CHECK: jmp far ptr _g
// CHECK: _f@3 endp
extern void g(void);
void f(unsigned char a, unsigned char b)
{
    if (a > 5 || b < 3)
        g();
}
