;; name: B$COLR, B$LOCT, B$CSCN
;; desc: COLOR, LOCATE and SCREEN with the arguments given, the call's block
;;       popped
;;
;; args: [in] count:word    | words that follow
;;            (flag:word, value:word)...
;;                          | per argument; no value where the flag is 0
;; retn: none; the entry pops its whole block (LL$POPBLOCK)
;;
;; chng: oct/26 written [ali]
;;       dec/18 split from varargs.asm [ali]
;; obs.: the C routines (screen.c) take the block's address in ax.

                .model  medium, pascal
                .386
                option  proc:private

                include qb.inc
                include stackblock.inc

                extrn   LL$POPBLOCK:near

screen_color    proto   far fastcall :word
screen_locate   proto   far fastcall :word
screen_mode     proto   far fastcall :word

;; the screen statements differ in the C routine alone
BLOCKPROC       macro   entry:req, handler:req
entry           proc    far public\
                        count:word

                ;; the count and the words past it
                invoke  handler, addr count

                movzx   ebx, count
                lea     bx, [2*ebx+2]           ;; bytes the caller pushed
                jmp     LL$POPBLOCK
entry           endp
                endm

STACKBLOCK_TEXT segment
;; B$COLR, B$LOCT, B$CSCN - COLOR, LOCATE and SCREEN with the arguments given.
;;
;; Args:
;;     count (bp+6): words that follow.
;;     words (bp+8): (flag, value) for each argument; no value where the
;;                   flag is 0.
;;
;; Saves:    none (bp is popped by LL$POPBLOCK)
;; Clobbers: ax bx dx, flags
                BLOCKPROC B$COLR, screen_color
                BLOCKPROC B$LOCT, screen_locate
                BLOCKPROC B$CSCN, screen_mode
STACKBLOCK_TEXT ends
                end
