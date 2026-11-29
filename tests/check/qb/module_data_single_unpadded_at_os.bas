' RUN: llrm-qb %s --dialect qb45 --runtime qb45 -Os -S -o /dev/stdout
' InferAlignment raised a zero SINGLE read as a float to 4 at -Os, though
' BC_DATA stores its bytes: 2 bytes of padding after the 6-byte module data
' header (+16 B linked where it moved a paragraph-aligned segment).
' CHECK: $QB$DATA label byte
' CHECK-NEXT: db 000h,000h,000h,000h,000h,000h
' CHECK-NEXT: VX! label byte
DEFSNG A-Z
DIM SHARED vx AS SINGLE
vx = vx * 2!
PRINT vx
