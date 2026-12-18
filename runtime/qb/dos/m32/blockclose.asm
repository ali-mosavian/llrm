;; name: B$CLOS
;; desc: CLOSE the channels given, or all of them, flat, the call's block
;;       popped
;;
;; args: [in] count:dword   | channels to close, 0: all
;;            channel:dword...   | the channels
;; retn: none; the entry pops its whole block
;;
;; chng: oct/26 written [ali]
;;       dec/18 split from varargs.asm [ali]
;; obs.: C does the work (file_close in file.c) and takes the block's
;;       address. A value is the low 16 bits of its slot.

                .386
                .model  flat

                include stackblock.inc

                extrn   @file_close@4:near

SLOT            equ     4

.code
;; B$CLOS - CLOSE the channels given, or all of them.
;;
;; Args:
;;     count    (esp+4): channels to close, 0: all.
;;     channels (esp+8): that many dword slots, the channel numbers.
;;
;; Returns:
;;     To the caller, with the block popped.
;;
;; Saves:    none
;; Clobbers: eax ecx edx, flags
B$CLOS          proc

                ;; the channels, just past the count
                lea     eax, [esp+2*SLOT]
                ;; the count
                movzx   edx, word ptr [esp+SLOT]
                call    @file_close@4
                movzx   ecx, word ptr [esp+SLOT]
                ;; bytes the caller pushed
                lea     ecx, [4*ecx+SLOT]
                POPBLOCK
B$CLOS          endp
                end
