;; name: B$DDIM, B$RDIM, B$RDMP
;; desc: DIM and REDIM of a dynamic array, flat, the call's block popped
;;
;; args: (last pushed first, a dword slot each)
;;                      ad:dword           | the array descriptor
;;                      rankFeat:dword     | rank, features << 8 (low word)
;;                      elem:dword         | element size
;;                      upper, lower:dword | each dimension's bounds, the one
;;                                         | next to elem being the first
;;                                         | stored
;; retn: none; the entry pops its whole block
;;
;; chng: oct/26 written [ali]
;;       dec/18 split from varargs.asm [ali]
;; obs.: as the real-mode entries (the callee pops as many slots as the call
;;       pushed); C does the work (array_dim in array.c) and takes the
;;       block's address. The entries change eax, ecx and edx.

                .386
                .model  flat

                include stackblock.inc

                extrn   @array_dim@4:near

SLOT            equ     4
DIM_ALLOCATE    equ     0                       ;; enum DimMode, array.h
DIM_REALLOCATE  equ     1
DIM_PRESERVE    equ     2

.code
;; the DIM entries differ in the mode alone: the block, past the return, and
;; then the rank's bytes; the last made (`tail` given) holds the return the
;; others jump to
DIMPROC         macro   entry:req, mode:req, tail

entry           proc

                mov     eax, mode
                lea     edx, [esp+SLOT]         ;; the block: descriptor first
                call    @array_dim@4
        ifb     <tail>
                jmp     short dimpop
        else
dimpop::
                ;; rank
                movzx   ecx, byte ptr [esp+2*SLOT]
                lea     ecx, [8*ecx+3*SLOT]     ;; bytes the caller pushed
                POPBLOCK
        endif
entry           endp
                endm

;; B$DDIM, B$RDIM, B$RDMP - DIM (allocate), REDIM (reallocate) and REDIM
;; PRESERVE of a dynamic array.
;;
;; A dword slot each for the array descriptor, rank and features, and element
;; size, then two for each dimension.
;;
;; Args:
;;     ad       (esp+4):  the array descriptor, the start of the block.
;;     rankFeat (esp+8):  rank, features << 8 (the low word).
;;     elem     (esp+12): element size.
;;     bounds   (esp+16): upper, lower for each dimension, the one next to
;;                        elem being the first stored.
;;
;; Returns:
;;     To the caller, with the block popped.
;;
;; Saves:    none
;; Clobbers: eax ecx edx, flags
                DIMPROC B$RDIM, DIM_REALLOCATE
                DIMPROC B$RDMP, DIM_PRESERVE
                DIMPROC B$DDIM, DIM_ALLOCATE, tail
                end
