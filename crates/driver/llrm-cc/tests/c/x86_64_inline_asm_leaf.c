#include <stdint.h>

/* a leaf whose only work is an asm block with a memory operand: no call, so
   the pin keeps no frame and uses the red zone */
void control(const uint16_t cw)
{
    __asm__ volatile("fldcw %0" ::"m"(cw) : "memory");
}
