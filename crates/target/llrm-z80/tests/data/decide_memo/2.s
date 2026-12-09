	.area _CODE
_main::
L0_0:
	ld bc, #0
L0_2:
	ld hl, #_owner
	add hl, bc
	ld a, (hl)
	ld l, a
	rla
	sbc a, a
	ld h, a
	dec hl
	ld a, h
	add a, a
	sbc a, a
	ld e, a
	ld d, a
	push bc
	call _report
	pop bc
	inc bc
	ld a, c
	sub a, #4
	or a, b
	jr nz, L0_2
L0_3:
	ld de, #0
	ret
	.area _DATA
	.globl _owner
_owner::
	.db 1,254,3,252
