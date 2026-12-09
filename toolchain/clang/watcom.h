/* Open Watcom's headers on clang, force-included for the x86_*_wat targets, with -fdeclspec (`__declspec`).
   Its headers mark the library `__declspec(__watcall)`: the Watcom register convention. */
/* A function so marked takes that convention whatever the default is: clang's regcall, which llrm-llc lowers as __watcall (a variadic
   one takes its arguments on the stack). */
#undef __watcall
#define __watcall __attribute__((__regcall__))
#define __WAT_DS___watcall __watcall
#define __WAT_DS__WCCALLBACK
#define __declspec(name) __WAT_DS_##name
#define __WAT_DS___aborts __attribute__((noreturn))
#define __WAT_DS_aborts __attribute__((noreturn)) /* the released 2.0 headers' spelling */
#define __WAT_DS_dllimport
typedef __builtin_va_list __va_list;
#define __int64 long long
#ifdef __I86__
/* Watcom's keywords the 16-bit headers write. A based pointer is an offset in a segment named elsewhere: its own address space, so
   it does not convert to a data pointer. */
#define __interrupt __attribute__((__interrupt__))
#define __segment unsigned short
#define __based(segment) __attribute__((address_space(200)))
/* borland.h erases these; a function so marked takes its arguments on the stack. */
#undef cdecl
#undef _cdecl
#undef __cdecl
#undef _Cdecl
#define cdecl __attribute__((__cdecl__))
#define _cdecl __attribute__((__cdecl__))
#define __cdecl __attribute__((__cdecl__))
#define _Cdecl __attribute__((__cdecl__))
#endif
