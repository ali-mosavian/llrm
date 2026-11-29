/* The m68k rounding modes without an FPU. glibc's m68k <fenv.h> names them only with a 68881
   (bits/fenv.h): gcc -msoft-float and clang at -mcpu=68000 refuse a program that names them
   (QuickrBasic pfpu.c). These are the values glibc gives them with one; fesetround of any but
   FE_TONEAREST still fails at run time, as the soft-float C library says. Macros alone: including
   <fenv.h> here would fix a program's feature macros before it sets them (pext.c's memfd_create). */
#ifndef __HAVE_68881__
#define FE_TOWARDZERO (1 << 4)
#define FE_DOWNWARD (2 << 4)
#define FE_UPWARD (3 << 4)
#endif
