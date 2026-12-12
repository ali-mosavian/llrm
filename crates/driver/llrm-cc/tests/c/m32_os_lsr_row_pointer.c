/* QB dev_text_scroll: the row address `cells + row * 160` the fill loop reads is
   three instructions in the loop; LSR carried it as a pointer in the outer
   loop (a start in the preheader, a step each row): 249 B against 221 B. */
#include <stdint.h>
#include <string.h>

extern uint16_t (*cells)[80];
void draw_rows(unsigned, unsigned);

void scroll(unsigned top, unsigned bottom, unsigned lines, unsigned attribute)
{
    unsigned rows = bottom - top + 1, row, column;
    if (lines == 0 || lines >= rows)
        lines = rows;
    memmove(cells[top], cells[top + lines], (size_t)(rows - lines) * sizeof cells[0]);
    for (row = bottom + 1 - lines; row <= bottom; row++)
        for (column = 0; column < 80; column++)
            cells[row][column] = (uint16_t)(attribute << 8 | ' ');
    draw_rows(top, bottom);
}
