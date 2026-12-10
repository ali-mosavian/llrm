/* Vector divides by constants that differ by lane and of bytes, against the scalar operators: a wrong magic, shift or lane shows as a count. */
typedef int v4 __attribute__((vector_size(16)));
typedef unsigned u4 __attribute__((vector_size(16)));
typedef short v8 __attribute__((vector_size(16)));
typedef unsigned short u8 __attribute__((vector_size(16)));
typedef signed char v16 __attribute__((vector_size(16)));
typedef unsigned char u16 __attribute__((vector_size(16)));
__attribute__((noinline)) v4 sd0(v4 a) { v4 d={3,5,7,9}; return a / d; }
__attribute__((noinline)) u4 ud0(u4 a) { u4 d={3,5,7,9}; return a / d; }
__attribute__((noinline)) v4 sr0(v4 a) { v4 d={3,5,7,9}; return a % d; }
__attribute__((noinline)) u4 ur0(u4 a) { u4 d={3,5,7,9}; return a % d; }
__attribute__((noinline)) v4 sd1(v4 a) { v4 d={2,4,8,16}; return a / d; }
__attribute__((noinline)) u4 ud1(u4 a) { u4 d={2,4,8,16}; return a / d; }
__attribute__((noinline)) v4 sr1(v4 a) { v4 d={2,4,8,16}; return a % d; }
__attribute__((noinline)) u4 ur1(u4 a) { u4 d={2,4,8,16}; return a % d; }
__attribute__((noinline)) v4 sd2(v4 a) { v4 d={-3,5,-7,9}; return a / d; }
__attribute__((noinline)) u4 ud2(u4 a) { u4 d={3,5,7,9}; return a / d; }
__attribute__((noinline)) v4 sr2(v4 a) { v4 d={-3,5,-7,9}; return a % d; }
__attribute__((noinline)) u4 ur2(u4 a) { u4 d={3,5,7,9}; return a % d; }
__attribute__((noinline)) v4 sd3(v4 a) { v4 d={1,5,-1,641}; return a / d; }
__attribute__((noinline)) u4 ud3(u4 a) { u4 d={1,5,1,641}; return a / d; }
__attribute__((noinline)) v4 sr3(v4 a) { v4 d={1,5,-1,641}; return a % d; }
__attribute__((noinline)) u4 ur3(u4 a) { u4 d={1,5,1,641}; return a % d; }
__attribute__((noinline)) v4 sd4(v4 a) { v4 d={7,2147483647,-2147483647,6}; return a / d; }
__attribute__((noinline)) u4 ud4(u4 a) { u4 d={7,2147483647,2147483647,6}; return a / d; }
__attribute__((noinline)) v4 sr4(v4 a) { v4 d={7,2147483647,-2147483647,6}; return a % d; }
__attribute__((noinline)) u4 ur4(u4 a) { u4 d={7,2147483647,2147483647,6}; return a % d; }
__attribute__((noinline)) v8 hd0(v8 a) { v8 d={3,5,7,9,11,13,15,17}; return a / d; }
__attribute__((noinline)) u8 wd0(u8 a) { u8 d={3,5,7,9,11,13,15,17}; return a / d; }
__attribute__((noinline)) v8 hr0(v8 a) { v8 d={3,5,7,9,11,13,15,17}; return a % d; }
__attribute__((noinline)) u8 wr0(u8 a) { u8 d={3,5,7,9,11,13,15,17}; return a % d; }
__attribute__((noinline)) v8 hd1(v8 a) { v8 d={2,4,8,16,32,64,128,1}; return a / d; }
__attribute__((noinline)) u8 wd1(u8 a) { u8 d={2,4,8,16,32,64,128,1}; return a / d; }
__attribute__((noinline)) v8 hr1(v8 a) { v8 d={2,4,8,16,32,64,128,1}; return a % d; }
__attribute__((noinline)) u8 wr1(u8 a) { u8 d={2,4,8,16,32,64,128,1}; return a % d; }
__attribute__((noinline)) v8 hd2(v8 a) { v8 d={-3,5,-7,9,11,-13,15,32767}; return a / d; }
__attribute__((noinline)) u8 wd2(u8 a) { u8 d={3,5,7,9,11,13,15,32767}; return a / d; }
__attribute__((noinline)) v8 hr2(v8 a) { v8 d={-3,5,-7,9,11,-13,15,32767}; return a % d; }
__attribute__((noinline)) u8 wr2(u8 a) { u8 d={3,5,7,9,11,13,15,32767}; return a % d; }
__attribute__((noinline)) v16 bsd3p(v16 a) { v16 d={3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3}; return a / d; }
__attribute__((noinline)) u16 bud3(u16 a) { u16 d={3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3}; return a / d; }
__attribute__((noinline)) v16 bsr3p(v16 a) { v16 d={3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3}; return a % d; }
__attribute__((noinline)) u16 bur3(u16 a) { u16 d={3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3}; return a % d; }
__attribute__((noinline)) v16 bsd7p(v16 a) { v16 d={7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7}; return a / d; }
__attribute__((noinline)) u16 bud7(u16 a) { u16 d={7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7}; return a / d; }
__attribute__((noinline)) v16 bsr7p(v16 a) { v16 d={7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7}; return a % d; }
__attribute__((noinline)) u16 bur7(u16 a) { u16 d={7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7}; return a % d; }
__attribute__((noinline)) v16 bsd10p(v16 a) { v16 d={10,10,10,10,10,10,10,10,10,10,10,10,10,10,10,10}; return a / d; }
__attribute__((noinline)) u16 bud10(u16 a) { u16 d={10,10,10,10,10,10,10,10,10,10,10,10,10,10,10,10}; return a / d; }
__attribute__((noinline)) v16 bsr10p(v16 a) { v16 d={10,10,10,10,10,10,10,10,10,10,10,10,10,10,10,10}; return a % d; }
__attribute__((noinline)) u16 bur10(u16 a) { u16 d={10,10,10,10,10,10,10,10,10,10,10,10,10,10,10,10}; return a % d; }
__attribute__((noinline)) v16 bsd100p(v16 a) { v16 d={100,100,100,100,100,100,100,100,100,100,100,100,100,100,100,100}; return a / d; }
__attribute__((noinline)) u16 bud100(u16 a) { u16 d={100,100,100,100,100,100,100,100,100,100,100,100,100,100,100,100}; return a / d; }
__attribute__((noinline)) v16 bsr100p(v16 a) { v16 d={100,100,100,100,100,100,100,100,100,100,100,100,100,100,100,100}; return a % d; }
__attribute__((noinline)) u16 bur100(u16 a) { u16 d={100,100,100,100,100,100,100,100,100,100,100,100,100,100,100,100}; return a % d; }
__attribute__((noinline)) v16 bsd3n(v16 a) { v16 d={-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3}; return a / d; }
__attribute__((noinline)) v16 bsr3n(v16 a) { v16 d={-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3,-3}; return a % d; }
__attribute__((noinline)) v16 bsd7n(v16 a) { v16 d={-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7}; return a / d; }
__attribute__((noinline)) v16 bsr7n(v16 a) { v16 d={-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7,-7}; return a % d; }
__attribute__((noinline)) v16 bsd100n(v16 a) { v16 d={-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100}; return a / d; }
__attribute__((noinline)) v16 bsr100n(v16 a) { v16 d={-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100,-100}; return a % d; }
__attribute__((noinline)) v16 bsd127p(v16 a) { v16 d={127,127,127,127,127,127,127,127,127,127,127,127,127,127,127,127}; return a / d; }
__attribute__((noinline)) u16 bud127(u16 a) { u16 d={127,127,127,127,127,127,127,127,127,127,127,127,127,127,127,127}; return a / d; }
__attribute__((noinline)) v16 bsr127p(v16 a) { v16 d={127,127,127,127,127,127,127,127,127,127,127,127,127,127,127,127}; return a % d; }
__attribute__((noinline)) u16 bur127(u16 a) { u16 d={127,127,127,127,127,127,127,127,127,127,127,127,127,127,127,127}; return a % d; }
int main(void)
{
    unsigned bad = 0;
    int sv[] = {0, 1, -1, 2, -2, 3, 7, 100, -100, 127, -127, 255, 2147483647, -2147483646, 123456789, -987654321, 65535, 32767, -32767, 40000};
    int n = sizeof sv / sizeof sv[0], i, j, k;
    for (i = 0; i < n; i++)
        for (j = 0; j < n; j++) {
            v4 a = {sv[i], sv[j], sv[(i + j) % n], sv[(i * 3 + j) % n]};
            u4 ua = (u4)a;
            v8 b = {(short)sv[i], (short)sv[j], (short)sv[(i + j) % n], (short)sv[(i * 3 + j) % n], (short)sv[(i + 2 * j) % n], (short)sv[j], (short)-sv[i], (short)sv[(j * 5 + i) % n]};
            u8 ub = (u8)b;
            v16 sb = (v16)b;
            u16 ub8 = (u16)b;
            for (k = 0; k < 4; k++) { int dd[4] = {3,5,7,9}; if (sd0(a)[k] != a[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {3,5,7,9}; if (ud0(ua)[k] != ua[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {3,5,7,9}; if (sr0(a)[k] != a[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {3,5,7,9}; if (ur0(ua)[k] != ua[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {2,4,8,16}; if (sd1(a)[k] != a[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {2,4,8,16}; if (ud1(ua)[k] != ua[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {2,4,8,16}; if (sr1(a)[k] != a[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {2,4,8,16}; if (ur1(ua)[k] != ua[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {-3,5,-7,9}; if (sd2(a)[k] != a[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {3,5,7,9}; if (ud2(ua)[k] != ua[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {-3,5,-7,9}; if (sr2(a)[k] != a[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {3,5,7,9}; if (ur2(ua)[k] != ua[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {1,5,-1,641}; if (sd3(a)[k] != a[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {1,5,1,641}; if (ud3(ua)[k] != ua[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {1,5,-1,641}; if (sr3(a)[k] != a[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {1,5,1,641}; if (ur3(ua)[k] != ua[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {7,2147483647,-2147483647,6}; if (sd4(a)[k] != a[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {7,2147483647,2147483647,6}; if (ud4(ua)[k] != ua[k] / dd[k]) bad++; }
            for (k = 0; k < 4; k++) { int dd[4] = {7,2147483647,-2147483647,6}; if (sr4(a)[k] != a[k] % dd[k]) bad++; }
            for (k = 0; k < 4; k++) { unsigned dd[4] = {7,2147483647,2147483647,6}; if (ur4(ua)[k] != ua[k] % dd[k]) bad++; }
            for (k = 0; k < 8; k++) { short dd[8] = {3,5,7,9,11,13,15,17}; if (hd0(b)[k] != (short)(b[k] / dd[k])) bad++; }
            for (k = 0; k < 8; k++) { unsigned short dd[8] = {3,5,7,9,11,13,15,17}; if (wd0(ub)[k] != (unsigned short)(ub[k] / dd[k])) bad++; }
            for (k = 0; k < 8; k++) { short dd[8] = {3,5,7,9,11,13,15,17}; if (hr0(b)[k] != (short)(b[k] % dd[k])) bad++; }
            for (k = 0; k < 8; k++) { unsigned short dd[8] = {3,5,7,9,11,13,15,17}; if (wr0(ub)[k] != (unsigned short)(ub[k] % dd[k])) bad++; }
            for (k = 0; k < 8; k++) { short dd[8] = {2,4,8,16,32,64,128,1}; if (hd1(b)[k] != (short)(b[k] / dd[k])) bad++; }
            for (k = 0; k < 8; k++) { unsigned short dd[8] = {2,4,8,16,32,64,128,1}; if (wd1(ub)[k] != (unsigned short)(ub[k] / dd[k])) bad++; }
            for (k = 0; k < 8; k++) { short dd[8] = {2,4,8,16,32,64,128,1}; if (hr1(b)[k] != (short)(b[k] % dd[k])) bad++; }
            for (k = 0; k < 8; k++) { unsigned short dd[8] = {2,4,8,16,32,64,128,1}; if (wr1(ub)[k] != (unsigned short)(ub[k] % dd[k])) bad++; }
            for (k = 0; k < 8; k++) { short dd[8] = {-3,5,-7,9,11,-13,15,32767}; if (hd2(b)[k] != (short)(b[k] / dd[k])) bad++; }
            for (k = 0; k < 8; k++) { unsigned short dd[8] = {3,5,7,9,11,13,15,32767}; if (wd2(ub)[k] != (unsigned short)(ub[k] / dd[k])) bad++; }
            for (k = 0; k < 8; k++) { short dd[8] = {-3,5,-7,9,11,-13,15,32767}; if (hr2(b)[k] != (short)(b[k] % dd[k])) bad++; }
            for (k = 0; k < 8; k++) { unsigned short dd[8] = {3,5,7,9,11,13,15,32767}; if (wr2(ub)[k] != (unsigned short)(ub[k] % dd[k])) bad++; }
            for (k = 0; k < 16; k++) if (bsd3p(sb)[k] != (signed char)(sb[k] / 3)) bad++;
            for (k = 0; k < 16; k++) if (bud3(ub8)[k] != (unsigned char)(ub8[k] / 3)) bad++;
            for (k = 0; k < 16; k++) if (bsr3p(sb)[k] != (signed char)(sb[k] % 3)) bad++;
            for (k = 0; k < 16; k++) if (bur3(ub8)[k] != (unsigned char)(ub8[k] % 3)) bad++;
            for (k = 0; k < 16; k++) if (bsd7p(sb)[k] != (signed char)(sb[k] / 7)) bad++;
            for (k = 0; k < 16; k++) if (bud7(ub8)[k] != (unsigned char)(ub8[k] / 7)) bad++;
            for (k = 0; k < 16; k++) if (bsr7p(sb)[k] != (signed char)(sb[k] % 7)) bad++;
            for (k = 0; k < 16; k++) if (bur7(ub8)[k] != (unsigned char)(ub8[k] % 7)) bad++;
            for (k = 0; k < 16; k++) if (bsd10p(sb)[k] != (signed char)(sb[k] / 10)) bad++;
            for (k = 0; k < 16; k++) if (bud10(ub8)[k] != (unsigned char)(ub8[k] / 10)) bad++;
            for (k = 0; k < 16; k++) if (bsr10p(sb)[k] != (signed char)(sb[k] % 10)) bad++;
            for (k = 0; k < 16; k++) if (bur10(ub8)[k] != (unsigned char)(ub8[k] % 10)) bad++;
            for (k = 0; k < 16; k++) if (bsd100p(sb)[k] != (signed char)(sb[k] / 100)) bad++;
            for (k = 0; k < 16; k++) if (bud100(ub8)[k] != (unsigned char)(ub8[k] / 100)) bad++;
            for (k = 0; k < 16; k++) if (bsr100p(sb)[k] != (signed char)(sb[k] % 100)) bad++;
            for (k = 0; k < 16; k++) if (bur100(ub8)[k] != (unsigned char)(ub8[k] % 100)) bad++;
            for (k = 0; k < 16; k++) if (bsd3n(sb)[k] != (signed char)(sb[k] / -3)) bad++;
            for (k = 0; k < 16; k++) if (bsr3n(sb)[k] != (signed char)(sb[k] % -3)) bad++;
            for (k = 0; k < 16; k++) if (bsd7n(sb)[k] != (signed char)(sb[k] / -7)) bad++;
            for (k = 0; k < 16; k++) if (bsr7n(sb)[k] != (signed char)(sb[k] % -7)) bad++;
            for (k = 0; k < 16; k++) if (bsd100n(sb)[k] != (signed char)(sb[k] / -100)) bad++;
            for (k = 0; k < 16; k++) if (bsr100n(sb)[k] != (signed char)(sb[k] % -100)) bad++;
            for (k = 0; k < 16; k++) if (bsd127p(sb)[k] != (signed char)(sb[k] / 127)) bad++;
            for (k = 0; k < 16; k++) if (bud127(ub8)[k] != (unsigned char)(ub8[k] / 127)) bad++;
            for (k = 0; k < 16; k++) if (bsr127p(sb)[k] != (signed char)(sb[k] % 127)) bad++;
            for (k = 0; k < 16; k++) if (bur127(ub8)[k] != (unsigned char)(ub8[k] % 127)) bad++;
        }
    return bad != 0;
}
