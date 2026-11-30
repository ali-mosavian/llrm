typedef unsigned char u8;
typedef struct Node { u8 op; u8 pad[7]; u8 val; u8 type; } Node;
typedef struct { u8 pad[24]; Node *last; } Ast;
typedef struct { void *err; u8 pad[28]; Ast *ast; u8 pad2[44]; const u8 *p; } Comp;
void toinfo(Comp *, u8);
static long sys3(long n,long a,long b,long c){register long d0 __asm__("d0")=n,d1 __asm__("d1")=a,d2 __asm__("d2")=b,d3 __asm__("d3")=c;__asm__ volatile("trap #0":"+d"(d0):"d"(d1),"d"(d2),"d"(d3):"memory");return d0;}
static int cv_seen = -1;
static const u8 *end_seen;
static Ast *ast_seen;
u8 ast_type(const Node *n) { return n->type; }
void ast_conv(Ast *t, u8 cv, const u8 *end) { ast_seen = t; cv_seen = cv; end_seen = end; }
void mismatch(Comp *c) { (void)c; sys3(1, 2, 0, 0); for(;;); }
void synerr(Comp *c) { (void)c; sys3(1, 3, 0, 0); for(;;); }
int main(void)
{
    static const u8 text[4];
    static const struct { u8 info, cv, string; } cases[] = {{4, 2, 0}, {1, 0, 0}, {0, 1, 0}, {2, 3, 1}};
    for (int i = 0; i < 4; i++) {
        Node last = {0, {0}, 0, cases[i].string ? 64 : 0};
        Ast ast = {{0}, &last};
        Comp c = {0, {0}, &ast, {0}, text};
        cv_seen = -1; end_seen = 0; ast_seen = 0;
        toinfo(&c, cases[i].info);
        if (cv_seen != cases[i].cv || end_seen != text || ast_seen != &ast) return 10 + i;
    }
    return 0;
}
void _start(void){ int r = main(); sys3(1, r, 0, 0); for(;;); }
