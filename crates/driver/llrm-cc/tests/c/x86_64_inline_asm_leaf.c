#include <stdint.h>

/* a leaf whose only work is an asm block with a memory operand: no call, so
   the pin keeps no frame and uses the red zone */
void control(const uint16_t cw)
{
    __asm__ volatile("fldcw %0" ::"m"(cw) : "memory");
}

/* bytes the allocator cannot read, no stack pointer in the clobbers: the pin
   keeps no frame register for it (hasFPImpl has no inline-asm term) */
void barrier(const uint16_t cw)
{
    __asm__ volatile("nop" ::"m"(cw) : "memory");
}
