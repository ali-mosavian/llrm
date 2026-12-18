;; name: LL$POPBLOCK
;; desc: the return of the entries whose stack block has the length of the call
;;
;; chng: dec/18 split from varargs.asm [ali]
;; obs.: DIM and REDIM push every dimension's bounds, CLOSE every channel,
;;       and COLOR, LOCATE and SCREEN a flag and a value for each argument
;;       given, so the callee pops as many bytes as the call pushed (QB
;;       rt/dynamic.asm CleanStack, rt/dkutil.asm B$CLOS, rt/gwscr.asm). Each
;;       statement's entries are their own object (blockdim, blockclose,
;;       blockscreen): the linker takes whole objects, and one object for all
;;       of them linked the file and screen code into every program with a
;;       DIM. They share this segment, so their jump here stays near.

                .model  medium, pascal
                .386

                include stackblock.inc
                public  LL$POPBLOCK

STACKBLOCK_TEXT segment
;; LL$POPBLOCK - return from an entry, popping its block of arguments.
;;
;; Args:
;;     bytes (bx): the bytes the caller pushed.
;;     saved (sp): the entry's bp, then the far return address.
;;
;; Returns:
;;     To the caller, with the block popped.
;;
;; Saves:    none
;; Clobbers: ax dx, flags
LL$POPBLOCK     proc    near

                pop     bp
                pop     ax                      ;; return offset
                pop     dx                      ;; return segment
                add     sp, bx
                push    dx
                push    ax
                retf                            ;; to the far caller
LL$POPBLOCK     endp
STACKBLOCK_TEXT ends
                end
