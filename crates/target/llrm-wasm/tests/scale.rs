//! The passes are linear in the size of the function: doubling it must not
//! quadruple the work, counted in the thread's instructions (`work_of`): the
//! seconds ratio moves with the load of the host. A quadratic scan per register
//! (`use_empty`, `getVRegDef` over the whole function) did.

use llrm_wasm::Width;
use llrm_wasm::dag::Options;
use llrm_wasm::driver::assembly;

/// `n` diamonds in a row, each with a phi.
fn chain(n: usize) -> String {
    let mut text = String::from("define i32 @f(i32 %a) {\nentry:\n  br label %d0\n");
    for i in 0..n {
        text += &format!(
            "d{i}:\n  %c{i} = icmp slt i32 %a, {i}\n  br i1 %c{i}, label %t{i}, label %e{i}\n\
             t{i}:\n  %x{i} = add i32 %a, {i}\n  br label %e{i}\n\
             e{i}:\n  %j{i} = phi i32 [ %x{i}, %t{i} ], [ %a, %d{i} ]\n  br label %d{}\n",
            i + 1
        );
    }
    text + &format!("d{n}:\n  ret i32 %a\n}}\n")
}

fn best_of_three(n: usize) -> u64 {
    let text = chain(n);
    (0..3)
        .map(|_| llrm_support::debug::work_of(|| assembly(&text, Width::W32, Options::default()).expect("compiles")).1)
        .min()
        .unwrap()
}

#[test]
fn doubling_the_function_does_not_quadruple_the_time() {
    let (small, large) = (best_of_three(500), best_of_three(2000));
    // 4x the size: linear is 4x, quadratic 16x.
    assert!(large < 8 * small, "500 diamonds {small}, 2000 diamonds {large}: x{:.1}", large as f64 / small as f64);
}
