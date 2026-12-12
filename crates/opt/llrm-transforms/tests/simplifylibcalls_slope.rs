//! The pass is linear in the functions of a module: `strcmp(p, "x")` asks the
//! sizes of the module's globals, which are measured once for the module, not
//! once for each function. Doubling the functions (and the globals) must not
//! quadruple the work.
//!
//! The work is the thread's instructions (`llrm_support::debug::work_of`), not
//! seconds: under load 37 the seconds ratio read 1.99-3.37 on a head whose
//! instruction count equalled its base, and refused a merge batch (#11641).

use llrm_mir::libfunc::Routine;
use llrm_mir::passes::PassManager;
use llrm_mir::target::Neutral;
use llrm_transforms::simplifylibcalls::SimplifyLibCalls;

fn module(functions: usize) -> String {
    let mut text = String::from("@a = private constant [4 x i8] c\"abc\\00\"\ndeclare i32 @strcmp(ptr, ptr)\n");
    for at in 0..functions {
        text += &format!("@g{at} = global [4 x i8] zeroinitializer\n");
        text += &format!(
            "define i32 @f{at}(ptr dereferenceable(4) %p) {{\nb0:\n  %r = call i32 @strcmp(ptr %p, ptr @a)\n  %c = icmp eq i32 %r, 0\n  %z = zext i1 %c to i32\n  ret i32 %z\n}}\n"
        );
    }
    text
}

fn work(functions: usize) -> u64 {
    let text = module(functions);
    (0..3)
        .map(|_| {
            let mut module = llrm_mir::parse::module(&text).expect("parses");
            let mut manager = PassManager::default();
            let memcmp = Routine { standard: "memcmp", symbol: "memcmp".into(), calling_convention: 0 };
            manager.add(SimplifyLibCalls::with_routines(vec![memcmp]));
            let (_, spent) = llrm_support::debug::work_of(|| {
                manager.run_module(&mut module, std::rc::Rc::new(Neutral)).expect("runs");
            });
            assert!(llrm_mir::print::module(&module).contains("@memcmp(ptr %p, ptr @a, i64 4)"));
            spent
        })
        .min()
        .unwrap()
}

#[test]
fn test_doubling_the_functions_does_not_quadruple_the_work() {
    let (small, large) = (work(600), work(1200));
    eprintln!("600: {small}, 1200: {large}, ratio {:.2}", large as f64 / small as f64);
    assert!(large * 10 < 25 * small, "600 functions {small}, 1200 functions {large}");
}
