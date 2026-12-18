;; The stack-block entries' return (blockdim.asm, blockclose.asm,
;; blockscreen.asm): to the caller, its block popped. Inline, as it is the
;; size of a jump to it, so each statement's entries are an object of their
;; own and need no other.
;;
;; Args:
;;     bytes (ecx):  the bytes the caller pushed.
;;     return (esp): the return address.
;;
;; Clobbers: edx, flags
POPBLOCK        macro
                pop     edx                     ;; return address
                add     esp, ecx
                jmp     edx
                endm
