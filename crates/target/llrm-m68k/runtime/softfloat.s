# The soft-float runtime: libgcc's helper names over the FPU (68881 and up), the convention of a
# soft-float target: arguments on the stack, a float result in %d0, a double's in %d0 (high word)
# and %d1. The cross libgcc's own helpers return in %fp0, which code built for this target does
# not read (tests/all/softfloat_helpers.rs).
.text
.globl __adddf3
__adddf3:
	fmove.d 4(%sp),%fp0
	fadd.d 12(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __addsf3
__addsf3:
	fmove.s 4(%sp),%fp0
	fadd.s 8(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __subdf3
__subdf3:
	fmove.d 4(%sp),%fp0
	fsub.d 12(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __subsf3
__subsf3:
	fmove.s 4(%sp),%fp0
	fsub.s 8(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __muldf3
__muldf3:
	fmove.d 4(%sp),%fp0
	fmul.d 12(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __mulsf3
__mulsf3:
	fmove.s 4(%sp),%fp0
	fmul.s 8(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __divdf3
__divdf3:
	fmove.d 4(%sp),%fp0
	fdiv.d 12(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __divsf3
__divsf3:
	fmove.s 4(%sp),%fp0
	fdiv.s 8(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __extendsfdf2
__extendsfdf2:
	fmove.s 4(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __truncdfsf2
__truncdfsf2:
	fmove.d 4(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __floatsidf
__floatsidf:
	fmove.l 4(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __floatsisf
__floatsisf:
	fmove.l 4(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __fixdfsi
__fixdfsi:
	fmove.d 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fmove.l %fp0,%d0
	rts
.globl __eqdf2
__eqdf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __nedf2
__nedf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __ltdf2
__ltdf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __ledf2
__ledf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __gtdf2
__gtdf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __gedf2
__gedf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __eqsf2
__eqsf2:
	fmove.s 4(%sp),%fp0
	fcmp.s 8(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __nesf2
__nesf2:
	fmove.s 4(%sp),%fp0
	fcmp.s 8(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __ltsf2
__ltsf2:
	fmove.s 4(%sp),%fp0
	fcmp.s 8(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __lesf2
__lesf2:
	fmove.s 4(%sp),%fp0
	fcmp.s 8(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __gtsf2
__gtsf2:
	fmove.s 4(%sp),%fp0
	fcmp.s 8(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __gesf2
__gesf2:
	fmove.s 4(%sp),%fp0
	fcmp.s 8(%sp),%fp0
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	bra 3f
1:	moveq #-1,%d0
	bra 3f
2:	moveq #1,%d0
3:
	rts
.globl __fixsfsi
__fixsfsi:
	fmove.s 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fmove.l %fp0,%d0
	rts
.globl __floatunsidf
__floatunsidf:
	fmove.l 4(%sp),%fp0
	tst.l 4(%sp)
	bpl 1f
	fadd.d #0d4294967296,%fp0
1:	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __fixunsdfsi
__fixunsdfsi:
	fmove.d 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fcmp.d #0d2147483648,%fp0
	fblt 1f
	fsub.d #0d2147483648,%fp0
	fmove.l %fp0,%d0
	eori.l #0x80000000,%d0
	rts
1:	fmove.l %fp0,%d0
	rts
.globl __fixdfdi
__fixdfdi:
	fmove.d 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fmove.x %fp0,%fp1
	fmul.d #0d2.3283064365386963e-10,%fp1
	fintrz.x %fp1,%fp1
	fmove.l %fp1,%d0
	fmul.d #0d4294967296,%fp1
	fsub.x %fp1,%fp0
	ftst.x %fp0
	fbge 1f
	subq.l #1,%d0
	fadd.d #0d4294967296,%fp0
1:	fcmp.d #0d2147483648,%fp0
	fblt 2f
	fsub.d #0d2147483648,%fp0
	fmove.l %fp0,%d1
	eori.l #0x80000000,%d1
	rts
2:	fmove.l %fp0,%d1
	rts
.globl __unorddf2
__unorddf2:
	fmove.d 4(%sp),%fp0
	fcmp.d 12(%sp),%fp0
	fbun 1f
	moveq #0,%d0
	rts
1:	moveq #1,%d0
	rts
# long double: the 12-byte images on the stack, the first operand at the lowest address; a long double
# result goes through the buffer whose address is in %a1 and comes back in %a0 (gcc's -msoft-float).
.globl __addxf3
__addxf3:
	fmove.x 4(%sp),%fp0
	fadd.x 16(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __subxf3
__subxf3:
	fmove.x 4(%sp),%fp0
	fsub.x 16(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __mulxf3
__mulxf3:
	fmove.x 4(%sp),%fp0
	fmul.x 16(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __divxf3
__divxf3:
	fmove.x 4(%sp),%fp0
	fdiv.x 16(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __extendsfxf2
__extendsfxf2:
	fmove.s 4(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __extenddfxf2
__extenddfxf2:
	fmove.d 4(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __truncxfsf2
__truncxfsf2:
	fmove.x 4(%sp),%fp0
	fmove.s %fp0,-(%sp)
	move.l (%sp)+,%d0
	rts
.globl __truncxfdf2
__truncxfdf2:
	fmove.x 4(%sp),%fp0
	fmove.d %fp0,-(%sp)
	movem.l (%sp)+,%d0-%d1
	rts
.globl __floatsixf
__floatsixf:
	fmove.l 4(%sp),%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __floatunsixf
__floatunsixf:
	fmove.l 4(%sp),%fp0
	tst.l 4(%sp)
	bpl 1f
	fadd.d #0d4294967296,%fp0
1:	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
# a 64-bit integer is its high word (signed, or unsigned) times 2^32 plus its low word, unsigned: the
# 64-bit mantissa holds the sum exactly
.globl __floatdixf
__floatdixf:
	fmove.l 4(%sp),%fp0
	fmul.d #0d4294967296,%fp0
	fmove.l 8(%sp),%fp1
	tst.l 8(%sp)
	bpl 1f
	fadd.d #0d4294967296,%fp1
1:	fadd.x %fp1,%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __floatundixf
__floatundixf:
	fmove.l 4(%sp),%fp0
	tst.l 4(%sp)
	bpl 1f
	fadd.d #0d4294967296,%fp0
1:	fmul.d #0d4294967296,%fp0
	fmove.l 8(%sp),%fp1
	tst.l 8(%sp)
	bpl 2f
	fadd.d #0d4294967296,%fp1
2:	fadd.x %fp1,%fp0
	fmove.x %fp0,(%a1)
	move.l %a1,%a0
	rts
.globl __fixxfsi
__fixxfsi:
	fmove.x 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fmove.l %fp0,%d0
	rts
.globl __fixunsxfsi
__fixunsxfsi:
	fmove.x 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fcmp.d #0d2147483648,%fp0
	fblt 1f
	fsub.d #0d2147483648,%fp0
	fmove.l %fp0,%d0
	eori.l #0x80000000,%d0
	rts
1:	fmove.l %fp0,%d0
	rts
.globl __fixxfdi
__fixxfdi:
	fmove.x 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fmove.x %fp0,%fp1
	fmul.d #0d2.3283064365386963e-10,%fp1
	fintrz.x %fp1,%fp1
	fmove.l %fp1,%d0
	fmul.d #0d4294967296,%fp1
	fsub.x %fp1,%fp0
	ftst.x %fp0
	fbge 1f
	subq.l #1,%d0
	fadd.d #0d4294967296,%fp0
1:	fcmp.d #0d2147483648,%fp0
	fblt 2f
	fsub.d #0d2147483648,%fp0
	fmove.l %fp0,%d1
	eori.l #0x80000000,%d1
	rts
2:	fmove.l %fp0,%d1
	rts
.globl __fixunsxfdi
__fixunsxfdi:
	fmove.x 4(%sp),%fp0
	fintrz.x %fp0,%fp0
	fmove.x %fp0,%fp1
	fmul.d #0d2.3283064365386963e-10,%fp1
	fintrz.x %fp1,%fp1
	fmul.d #0d4294967296,%fp1
	fsub.x %fp1,%fp0
	fmul.d #0d2.3283064365386963e-10,%fp1
	fcmp.d #0d2147483648,%fp1
	fblt 1f
	fsub.d #0d2147483648,%fp1
	fmove.l %fp1,%d0
	eori.l #0x80000000,%d0
	bra 2f
1:	fmove.l %fp1,%d0
2:	fcmp.d #0d2147483648,%fp0
	fblt 3f
	fsub.d #0d2147483648,%fp0
	fmove.l %fp0,%d1
	eori.l #0x80000000,%d1
	rts
3:	fmove.l %fp0,%d1
	rts
.globl __eqxf2
__eqxf2:
	fmove.x 4(%sp),%fp0
	fcmp.x 16(%sp),%fp0
	fbeq 1f
	moveq #1,%d0
	rts
1:	moveq #0,%d0
	rts
.globl __nexf2
__nexf2:
	fmove.x 4(%sp),%fp0
	fcmp.x 16(%sp),%fp0
	fbeq 1f
	moveq #1,%d0
	rts
1:	moveq #0,%d0
	rts
# the three-way routines of libgcc (soft-fp): `__ltxf2` is `__lexf2` and `__gtxf2` is `__gexf2`, as the double
# ones above; the compare of a value with the 0 the routine's result is compared with is the whole answer. Less
# is -1, equal 0, greater 1; an unordered pair is 1 for `le`/`lt`, -1 for `ge`/`gt`.
.globl __ltxf2
__ltxf2:
.globl __lexf2
__lexf2:
	fmove.x 4(%sp),%fp0
	fcmp.x 16(%sp),%fp0
	fbun 3f
	fblt 1f
	fbgt 3f
	moveq #0,%d0
	rts
1:	moveq #-1,%d0
	rts
3:	moveq #1,%d0
	rts
.globl __gtxf2
__gtxf2:
.globl __gexf2
__gexf2:
	fmove.x 4(%sp),%fp0
	fcmp.x 16(%sp),%fp0
	fbun 1f
	fblt 1f
	fbgt 2f
	moveq #0,%d0
	rts
1:	moveq #-1,%d0
	rts
2:	moveq #1,%d0
	rts
.globl __unordxf2
__unordxf2:
	fmove.x 4(%sp),%fp0
	fcmp.x 16(%sp),%fp0
	fbun 1f
	moveq #0,%d0
	rts
1:	moveq #1,%d0
	rts
