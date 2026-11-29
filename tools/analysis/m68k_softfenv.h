/* For size bars only. glibc's m68k <fenv.h> names the rounding modes only with a 68881, so without
   one (68000, -msoft-float) QuickrBasic pfpu.c does not compile for any column. These are glibc's
   values with an FPU. At run time they do nothing: soft-float arithmetic ignores the mode (1/3 reads
   the same in all four), so no compiler's own environment may carry this. Macros alone: including
   <fenv.h> here would fix a program's feature macros before it sets them (pext.c's memfd_create). */
#if defined(__m68k__) && !defined(__HAVE_68881__)
#define FE_TOWARDZERO (1 << 4)
#define FE_DOWNWARD (2 << 4)
#define FE_UPWARD (3 << 4)
#endif
