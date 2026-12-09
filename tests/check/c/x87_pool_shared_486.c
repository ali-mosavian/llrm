// RUN: llrm-cc %s -m32 -O2 -march=i486 --isel=dag -S -o /dev/stdout
// A constant read five times is loaded once and read from the stack, as the pin (X87-POOL-SHARE dropped, #11083).
// CHECK-LABEL: kernel_ proc
// CHECK: fld dword ptr $K
// CHECK-NOT: $K
// CHECK: kernel_ endp
float kernel(float a, float b, float c, float d)
{
    float e = a * a + 0.01f;
    return a * 0.01f + b * 0.01f + c * 0.01f + d * 0.01f + e * 0.01f;
}
