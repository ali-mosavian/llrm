/* Built by gcc for a 68020 with its FPU: every float result here is in %fp0,
   as the platform's C library returns it. */
double twice(double);
float half(float);
void results(double, int *);
double scale(double x) { return x * 5; }
float scalef(float x) { return x * 3; }
double pow(double x, double n) { double r = 1; while (n-- > 0) r *= x; return r; }
double fmod(double x, double y) { return x - (int)(x / y) * y; }
double cos(double x) { return 1 - x * x / 2; }
double rint(double x) { return (int)(x + 0.5); }
/* a runtime routine fpu_rt.s lacks: its float argument is on the stack in
   either ABI, its result an int in %d0 */
int __fixsfsi(float x) { return x; }
static long sys3(long n,long a,long b,long c){register long d0 __asm__("d0")=n,d1 __asm__("d1")=a,d2 __asm__("d2")=b,d3 __asm__("d3")=c;__asm__ volatile("trap #0":"+d"(d0):"d"(d1),"d"(d2),"d"(d3):"memory");return d0;}
static void say(const char*s){int n=0;while(s[n])n++;sys3(4,1,(long)s,n);}
int main(void){
  static const int want[6] = {1024, 2, 100, 3, 10, 6};
  static const char *name[6] = {"pow\n", "fmod\n", "cos\n", "rint\n", "scale\n", "scalef\n"};
  volatile double x = 2;
  int got[6], bad = 0;
  results(x, got);
  for (int i = 0; i < 6; i++)
    if (got[i] != want[i]) { bad++; say("MISMATCH "); say(name[i]); }
  if (twice(x) != 4) { bad++; say("MISMATCH twice\n"); }
  if (half(x) != 1) { bad++; say("MISMATCH half\n"); }
  return bad;
}
void _start(void){ int r = main(); sys3(1, r, 0, 0); for(;;); }
