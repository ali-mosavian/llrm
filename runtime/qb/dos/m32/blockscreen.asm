;; name: B$COLR, B$LOCT, B$CSCN
;; desc: COLOR, LOCATE and SCREEN with the arguments given, flat, the call's
;;       block popped
;;
;; args: [in] count:dword   | slots that follow
;;            (flag, value)...   | per argument; no value where the flag is 0
;; retn: none; the entry pops its whole block
;;
;; chng: oct/26 written [ali]
;;       dec/18 split from varargs.asm [ali]
;; obs.: the C routines (screen.c) take the block's address. A value is the
;;       low 16 bits of its slot.

                .386
                .model  flat

                include stackblock.inc

                extrn   @screen_color@2:near
                extrn   @screen_locate@2:near
                extrn   @screen_mode@2:near

SLOT            equ     4

.code
;; the screen statements differ in the C routine alone; the last made (`tail`
;; given) holds the return the others jump to
BLOCKPROC       macro   entry:req, handler:req, tail

entry           proc

                ;; the count and the slots past it
                lea     eax, [esp+SLOT]
                call    handler
        ifb     <tail>
                jmp     short screenpop
        else
screenpop::
                movzx   ecx, word ptr [esp+SLOT]
                lea     ecx, [4*ecx+SLOT]       ;; bytes the caller pushed
                POPBLOCK
        endif
entry           endp
                endm

;; B$COLR, B$LOCT, B$CSCN - COLOR, LOCATE and SCREEN with the arguments given.
;;
;; Args:
;;     count (esp+4): slots that follow.
;;     slots (esp+8): (flag, value) for each argument; no value where the
;;                    flag is 0.
;;
;; Returns:
;;     To the caller, with the block popped.
;;
;; Saves:    none
;; Clobbers: eax ecx edx, flags
                BLOCKPROC B$COLR, @screen_color@2
                BLOCKPROC B$LOCT, @screen_locate@2
                BLOCKPROC B$CSCN, @screen_mode@2, tail
                end
