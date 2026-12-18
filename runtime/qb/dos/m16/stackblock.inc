;; The segment of the stack-block entries (blockpop.asm, blockdim.asm,
;; blockclose.asm, blockscreen.asm): one segment, so an entry's jump to
;; LL$POPBLOCK is near.
STACKBLOCK_TEXT segment byte public 'CODE'
STACKBLOCK_TEXT ends
