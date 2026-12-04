; elsewhere(i): probe(i) with SS:SP in a segment of its own, DS left on the data group.
.model medium
.386

public _elsewhere@3
extern _probe@3:far

OTHER segment para public 'FAR_DATA'
                db      1024 dup (?)
other_top       label word
OTHER ends

.code
_elsewhere@3 proc far
                push    si
                push    di
                mov     si, ss
                mov     di, sp
                mov     dx, OTHER
                cli
                mov     ss, dx
                mov     sp, offset OTHER:other_top
                sti
                push    si
                push    di
                call    far ptr _probe@3
                pop     di
                pop     si
                cli
                mov     ss, si
                mov     sp, di
                sti
                pop     di
                pop     si
                retf
_elsewhere@3 endp

end
