// Four dense cases: compares (4 x 7 B) beat a table (4 x 4 + 17 B). Twenty: the table beats 20 compares.
// A distinct callee per case, so the switch cannot fold into arithmetic on the argument.
extern void f0(void), f1(void), f2(void), f3(void), f4(void), f5(void), f6(void), f7(void), f8(void), f9(void), f10(void), f11(void), f12(void), f13(void), f14(void), f15(void), f16(void), f17(void), f18(void), f19(void);
void four(int x) { switch (x) { case 10: f0(); break; case 11: f1(); break; case 12: f2(); break; case 13: f3(); break; } }
void twenty(int x) {
    switch (x) {
    case 0: f0(); break;
    case 1: f1(); break;
    case 2: f2(); break;
    case 3: f3(); break;
    case 4: f4(); break;
    case 5: f5(); break;
    case 6: f6(); break;
    case 7: f7(); break;
    case 8: f8(); break;
    case 9: f9(); break;
    case 10: f10(); break;
    case 11: f11(); break;
    case 12: f12(); break;
    case 13: f13(); break;
    case 14: f14(); break;
    case 15: f15(); break;
    case 16: f16(); break;
    case 17: f17(); break;
    case 18: f18(); break;
    case 19: f19(); break;
    }
}
