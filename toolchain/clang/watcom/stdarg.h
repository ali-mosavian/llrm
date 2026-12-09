/* <stdarg.h> for Open Watcom's headers on clang. The headers' own `__va_list` and `va_list` stand, whatever form a release gives them (the
   pinned tree a pointer, a 2.0 release an array of one pointer): only the macros are clang's. Watcom's, which add to the address of the
   last named parameter, break where the optimizer treats that address as one object. */
#ifndef _WATCOM_STDARG_SHIM
#define _WATCOM_STDARG_SHIM
#include_next <stdarg.h>
#undef va_start
#undef va_arg
#undef va_end
#undef va_copy
/* The pointer the builtins take: the list itself, or the one an array holds. */
#define __wat_va_cell(ap) (*_Generic((ap), char **: (ap), default: &(ap)))
#define va_start(ap, last) __builtin_va_start(__wat_va_cell(ap), last)
#define va_arg(ap, type) __builtin_va_arg(__wat_va_cell(ap), type)
#define va_end(ap) __builtin_va_end(__wat_va_cell(ap))
#define va_copy(dst, src) __builtin_va_copy(__wat_va_cell(dst), __wat_va_cell(src))
#endif
