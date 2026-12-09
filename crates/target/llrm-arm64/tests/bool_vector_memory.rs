//! A `<N x i1>` in memory is its bits, lane `i` at bit `i`. Loading one and
//! extending it, and storing a compare as one, were refused ("CannotSelect
//! Load" and "Store"); the pin loads the byte, broadcasts it and tests each
//! lane's bit (`combineToExtendBoolVectorInReg`), and stores the lanes' bits
//! added across (`combineBoolVectorAndTruncateStore`). gcc's half checks every
//! pattern of two, four and eight lanes and two 16-lane ones; a 16-lane store
//! (`addp v.16b` three times, `str h0`) was refused ("ADDPv16i8 has no arm64
//! instruction yet").

#[path = "support/abi_run.rs"]
mod abi_run;

const IR: &str = r#"
define void @zext2(ptr %p, ptr %r) {
  %a = load <2 x i1>, ptr %p
  %z = zext <2 x i1> %a to <2 x i8>
  store <2 x i8> %z, ptr %r
  ret void
}
define void @sext2(ptr %p, ptr %r) {
  %a = load <2 x i1>, ptr %p
  %z = sext <2 x i1> %a to <2 x i16>
  store <2 x i16> %z, ptr %r
  ret void
}
define void @zext4(ptr %p, ptr %r) {
  %a = load <4 x i1>, ptr %p
  %z = zext <4 x i1> %a to <4 x i8>
  store <4 x i8> %z, ptr %r
  ret void
}
define void @sext4(ptr %p, ptr %r) {
  %a = load <4 x i1>, ptr %p
  %z = sext <4 x i1> %a to <4 x i16>
  store <4 x i16> %z, ptr %r
  ret void
}
define void @zext8(ptr %p, ptr %r) {
  %a = load <8 x i1>, ptr %p
  %z = zext <8 x i1> %a to <8 x i8>
  store <8 x i8> %z, ptr %r
  ret void
}
define void @sext8(ptr %p, ptr %r) {
  %a = load <8 x i1>, ptr %p
  %z = sext <8 x i1> %a to <8 x i16>
  store <8 x i16> %z, ptr %r
  ret void
}
define void @zext16(ptr %p, ptr %r) {
  %a = load <16 x i1>, ptr %p
  %z = zext <16 x i1> %a to <16 x i8>
  store <16 x i8> %z, ptr %r
  ret void
}
define void @sext16(ptr %p, ptr %r) {
  %a = load <16 x i1>, ptr %p
  %z = sext <16 x i1> %a to <16 x i16>
  store <16 x i16> %z, ptr %r
  ret void
}
define void @bits2(ptr %p, ptr %r) {
  %a = load <2 x i8>, ptr %p
  %c = icmp ne <2 x i8> %a, zeroinitializer
  store <2 x i1> %c, ptr %r
  ret void
}
define void @bits4(ptr %p, ptr %r) {
  %a = load <4 x i8>, ptr %p
  %c = icmp ne <4 x i8> %a, zeroinitializer
  store <4 x i1> %c, ptr %r
  ret void
}
define void @bits8(ptr %p, ptr %r) {
  %a = load <8 x i8>, ptr %p
  %c = icmp ne <8 x i8> %a, zeroinitializer
  store <8 x i1> %c, ptr %r
  ret void
}
define void @bits16(ptr %p, ptr %r) {
  %a = load <16 x i8>, ptr %p
  %c = icmp ne <16 x i8> %a, zeroinitializer
  store <16 x i1> %c, ptr %r
  ret void
}
"#;

const C: &str = r#"#include <stdint.h>
#include <string.h>
void zext2(void *, void *);
void sext2(void *, void *);
void zext4(void *, void *);
void sext4(void *, void *);
void zext8(void *, void *);
void sext8(void *, void *);
void zext16(void *, void *);
void sext16(void *, void *);
void bits2(void *, void *);
void bits4(void *, void *);
void bits8(void *, void *);
void bits16(void *, void *);

/* lane i of a bool vector is bit i of its first bytes (little-endian) */
static int load_ok(int n, unsigned pattern) {
    uint8_t in[2] = { pattern & 0xff, pattern >> 8 };
    uint8_t z[16];
    int16_t s[16];
    memset(z, 0xaa, sizeof z);
    memset(s, 0x55, sizeof s);
    switch (n) {
    case 2: zext2(in, z); sext2(in, s); break;
    case 4: zext4(in, z); sext4(in, s); break;
    case 8: zext8(in, z); sext8(in, s); break;
    default: zext16(in, z); sext16(in, s); break;
    }
    for (int i = 0; i < n; i++) {
        int bit = (pattern >> i) & 1;
        if (z[i] != bit || s[i] != -bit) return 0;
    }
    return 1;
}

static int store_ok(int n, unsigned pattern) {
    uint8_t in[8], out = 0xa5;
    for (int i = 0; i < n; i++) in[i] = ((pattern >> i) & 1) ? (uint8_t)(i + 1) : 0;
    switch (n) {
    case 2: bits2(in, &out); break;
    case 4: bits4(in, &out); break;
    default: bits8(in, &out); break;
    }
    unsigned mask = (1u << n) - 1;
    return (out & mask) == pattern;
}

/* ADDPv16i8 was no instruction: a 16-lane store was refused */
static int store16_ok(unsigned pattern) {
    uint8_t in[16], out[2] = { 0xa5, 0x5a };
    for (int i = 0; i < 16; i++) in[i] = ((pattern >> i) & 1) ? (uint8_t)(i + 1) : 0;
    bits16(in, out);
    return out[0] == (pattern & 0xff) && out[1] == (pattern >> 8);
}

int main(void) {
    for (int n = 2; n <= 16; n *= 2)
        for (unsigned p = 0; p < (1u << n) && p < 256; p++) {
            if (!load_ok(n, p)) return 1;
            if (n <= 8 && !store_ok(n, p)) return 2;
        }
    for (unsigned p = 0; p < 65536; p += 257)
        if (!store16_ok(p ^ (p >> 3))) return 4;
    return load_ok(16, 0xa5c3) && load_ok(16, 0xffff) && store16_ok(0xa5c3) && store16_ok(0xffff) ? 0 : 3;
}
"#;

#[test]
fn a_bool_vector_in_memory_is_its_bits() {
    abi_run::run(IR, C);
}
