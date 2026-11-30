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
