// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=i486 -O1 -S -o /dev/stdout
// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=i486 -O2 -S -o /dev/stdout
// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=i486 -Os -S -o /dev/stdout
// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=pentium -O1 -S -o /dev/stdout
// A one-slot frame is `push eax` / `pop ecx` at every level and CPU, as the pin (`emitSPUpdate`).
// CHECK-LABEL: _f proc
// CHECK: push eax
// CHECK: pop ecx
int f(int n)
{
    volatile int t = n;
    return t + 1;
}
