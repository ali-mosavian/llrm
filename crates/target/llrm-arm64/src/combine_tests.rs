use super::*;

/// Asserts that four times the length takes less than `bound` times the
/// instructions (linear work is 4, quadratic 16, cubic 64): counted, as a
/// loaded machine stretches time.
fn assert_growth(
    length: u32,
    bound: u64,
    work: impl Fn(u32) -> u64,
) {
    let (small, large) = (work(length), work(4 * length));
    assert!(large < bound * small, "{small} instructions for {length}, {large} for four times that");
}

/// The instructions `run` takes on a block of `ops`, and the block it leaves.
fn combined(
    mut function: MFunc,
    mut ops: Vec<Op>,
) -> (MFunc, u64) {
    ops.push(Op::Return { uses: vec![], tail: None });
    function.blocks.push(crate::mfunc::MBlock { label: "entry".into(), ops: ops.into() });
    let ((), work) = llrm_support::debug::work_of(|| run(&mut function, false));
    (function, work)
}

/// A block of adds of two registers made outside it: each root looked back
/// through every instruction before it for a product and a sibling (no scan
/// finds one), 450 M operations visited for 30,000 adds: a function with
/// thousands of independent compares spent half its compile there.
#[test]
fn a_long_block_of_adds_is_not_scanned_back_from_every_root() {
    assert_growth(2_000, 6, |adds| {
        let mut function = MFunc::new("f");
        let (a, b) = (function.gpr(), function.gpr());
        let ops = (0..adds)
            .map(|_| {
                let rd = function.gpr();
                Op::I(Inst::AddSubShifted {
                    op: AddSub { subtract: false, set_flags: false },
                    width: Width::W,
                    rd,
                    rn: a,
                    rm: b,
                    shift: Shift::Lsl,
                    amount: 0,
                })
            })
            .collect();
        combined(function, ops).1
    });
}

/// `mul` + `add` pairs in one block: each root's depth trace walked every read
/// back through the block for its definition, and was made again for every
/// candidate; 800 pairs took 20 s, 1,500 took 140 s. Each pair is fused
/// (`madd`), and each fusion traces the block once more: quadratic, not cubic.
#[test]
fn a_long_block_of_products_is_traced_once_per_change() {
    assert_growth(50, 32, |pairs| {
        let mut function = MFunc::new("f");
        let (a, b, c) = (function.gpr(), function.gpr(), function.gpr());
        let mut ops = vec![];
        for _ in 0..pairs {
            let (product, sum) = (function.gpr(), function.gpr());
            ops.push(Op::I(Inst::ThreeSource {
                op: Mul3::Madd,
                width: Width::W,
                rd: product,
                rn: a,
                rm: b,
                ra: Gpr::R31,
            }));
            ops.push(Op::I(Inst::AddSubShifted {
                op: AddSub { subtract: false, set_flags: false },
                width: Width::W,
                rd: sum,
                rn: product,
                rm: c,
                shift: Shift::Lsl,
                amount: 0,
            }));
        }
        let (function, work) = combined(function, ops);
        let fused = function.blocks[0]
            .ops
            .iter()
            .filter(|op| matches!(op, Op::I(Inst::ThreeSource { ra, .. }) if *ra != Gpr::R31))
            .count();
        assert_eq!(fused, pairs as usize, "premise: each pair is a madd");
        work
    });
}
