/* glibc's m68k <fenv.h> names the rounding modes only with an FPU (bits/fenv.h): gcc -msoft-float
   refuses a program that names them (QuickrBasic pfpu.c). These are the values glibc gives them
   with a 68881. Macros alone: including <fenv.h> here would fix the program's feature macros
   before it sets them (pext.c's memfd_create). */
#ifndef __HAVE_68881__
#define FE_TOWARDZERO (1 << 4)
#define FE_DOWNWARD (2 << 4)
#define FE_UPWARD (3 << 4)
#endif
