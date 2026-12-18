;; name: B$CLOS
;; desc: CLOSE the channels given, or all of them, the call's block popped
;;
;; args: [in] count:word    | channels to close, 0: all
;;            channel:word...    | the channels
;; retn: none; the entry pops its whole block (LL$POPBLOCK)
;;
;; chng: oct/26 written [ali]
;;       dec/18 split from varargs.asm [ali]
;; obs.: C does the work (file_close in file.c) and takes the block's address
;;       in dx.

                .model  medium, pascal
                .386
                option  proc:private

                include qb.inc
                include stackblock.inc

                extrn   LL$POPBLOCK:near

file_close      proto   far fastcall :word, :word

STACKBLOCK_TEXT segment
;; B$CLOS - CLOSE the channels given, or all of them.
;;
;; Args:
;;     count    (bp+6): channels to close, 0: all.
;;     channels (bp+8): that many words, the channel numbers.
;;
;; Saves:    none (bp is popped by LL$POPBLOCK)
;; Clobbers: ax bx dx, flags
B$CLOS          proc    far public\
                        channel:word, count:word

                invoke  file_close, addr channel, count

                movzx   ebx, count
                lea     bx, [2*ebx+2]           ;; bytes the caller pushed
                jmp     LL$POPBLOCK
B$CLOS          endp
STACKBLOCK_TEXT ends
                end
