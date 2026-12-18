;; name: B$DDIM, B$RDIM, B$RDMP
;; desc: DIM and REDIM of a dynamic array, the call's block popped
;;
;; args: (last pushed first)
;;                      ad:word           | the array descriptor
;;                      rankFeat:word     | rank, features << 8
;;                      elem:word         | element size
;;                      upper, lower:word | each dimension's bounds, the one
;;                                        | next to elem being the first stored
;; retn: none; the entry pops its whole block (LL$POPBLOCK)
;;
;; chng: oct/26 written [ali]
;;       dec/18 split from varargs.asm [ali]
;; obs.: C does the work (array_dim in array.c) and takes the block's address
;;       in dx.

                .model  medium, pascal
                .386
                option  proc:private

                include qb.inc
                include stackblock.inc

                extrn   LL$POPBLOCK:near

;; fastcall: ax, dx (the C side, regparm3, takes them so); the name is
;; @array_dim@4
array_dim       proto   far fastcall :word, :word

DIM_ALLOCATE    equ     0                       ;; enum DimMode, array.h
DIM_REALLOCATE  equ     1
DIM_PRESERVE    equ     2

;; the DIM entries differ in the mode alone; the last made (`tail` given)
;; holds the return the others jump to
DIMPROC         macro   entry:req, mode:req, tail
entry           proc    far public\
                        elem:word, rankFeat:word, ad:ptr word

                ;; the block, past bp and the return
                invoke  array_dim, mode, addr ad
        ifb     <tail>
                jmp     short dimpop
        else
dimpop::
                movzx   ebx, B rankFeat         ;; rank
                lea     bx, [4*ebx+6]           ;; bytes the caller pushed
                jmp     LL$POPBLOCK
        endif
entry           endp
                endm

STACKBLOCK_TEXT segment
;; B$DDIM, B$RDIM, B$RDMP - DIM (allocate), REDIM (reallocate) and REDIM
;; PRESERVE of a dynamic array.
;;
;; The call pushed a word each for the array descriptor, rank and features,
;; and element size, then four bytes for each dimension.
;;
;; Args:
;;     ad       (bp+6):  the array descriptor, the start of the block.
;;     rankFeat (bp+8):  rank, features << 8.
;;     elem     (bp+10): element size.
;;     bounds   (bp+12): upper, lower words for each dimension, the one next
;;                       to elem being the first stored.
;;
;; Saves:    none (bp is popped by LL$POPBLOCK)
;; Clobbers: ax bx dx, flags
                DIMPROC B$RDIM, DIM_REALLOCATE
                DIMPROC B$RDMP, DIM_PRESERVE
                DIMPROC B$DDIM, DIM_ALLOCATE, tail
STACKBLOCK_TEXT ends
                end
