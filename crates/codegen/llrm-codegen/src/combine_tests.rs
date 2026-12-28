use super::*;

/// A block of a made-up machine: `mul` takes `MUL`, `add` 1, `madd` `madd`,
/// and a load takes 10.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    Mul(Reg, Reg, Reg),
    Add(Reg, Reg, Reg),
    Madd(Reg, Reg, Reg, Reg),
    Load(Reg),
}

const MUL: u32 = 3;

struct Toy {
    ops: Vec<Op>,
    madd_latency: u32,
    /// The accumulator of `madd` is read this many cycles late (`ReadIMA`).
    accumulator_advance: u32,
    must_reduce_depth: bool,
    /// How many instructions read each register, before the pass.
    readers: FxHashMap<Reg, usize>,
}

impl Toy {
    fn new(
        ops: Vec<Op>,
        madd_latency: u32,
    ) -> Self {
        Self { ops, madd_latency, accumulator_advance: 2, must_reduce_depth: false, readers: FxHashMap::default() }
    }

    fn node_of(
        &self,
        op: &Op,
    ) -> Node {
        let plain = |reg: Reg| Use { reg, advance: 0 };
        match *op {
            Op::Mul(d, a, b) => Node::new(&[d], &[plain(a), plain(b)], MUL),
            Op::Add(d, a, b) => Node::new(&[d], &[plain(a), plain(b)], 1),
            Op::Madd(d, a, b, c) => Node::new(
                &[d],
                &[plain(a), plain(b), Use { reg: c, advance: self.accumulator_advance }],
                self.madd_latency,
            ),
            Op::Load(d) => Node::new(&[d], &[], 10),
        }
    }
}

impl CombinerIsa for Toy {
    type Inst = Op;
    type Pattern = (usize, Reg);

    fn node(
        &self,
        op: &Op,
    ) -> Node {
        self.node_of(op)
    }

    /// `add t, c` where `t` is made by a `mul` nothing else reads.
    fn patterns(
        &self,
        walked: &Walked<Op>,
        root: usize,
    ) -> Vec<(usize, Reg)> {
        let Op::Add(_, x, y) = *walked.inst(root) else { return vec![] };
        let product = |operand: Reg| {
            let at = walked.definition_before(operand, root)?;
            (matches!(walked.inst(at), Op::Mul(..)) && self.readers.get(&operand) == Some(&1)).then_some((at, operand))
        };
        [x, y].into_iter().filter_map(product).collect()
    }

    fn generate(
        &mut self,
        walked: &Walked<Op>,
        root: usize,
        (mul, product): (usize, Reg),
    ) -> Option<Replacement<Op>> {
        let (&Op::Mul(_, a, b), &Op::Add(d, x, y)) = (walked.inst(mul), walked.inst(root)) else { return None };
        let c = if x == product { y } else { x };
        Some(Replacement { inserted: vec![Op::Madd(d, a, b, c)], deleted: vec![mul, root] })
    }

    fn objective(
        &self,
        _pattern: (usize, Reg),
    ) -> Objective {
        if self.must_reduce_depth { Objective::MustReduceDepth } else { Objective::Default }
    }
}

/// The pass on `toy.ops`: whether anything was replaced.
fn combined(
    toy: &mut Toy,
    setting: Setting,
) -> bool {
    let ops = std::mem::take(&mut toy.ops);
    let mut readers = FxHashMap::default();
    for used in ops.iter().flat_map(|op| toy.node_of(op).uses) {
        *readers.entry(used.reg).or_default() += 1;
    }
    toy.readers = readers;
    let (ops, changed) = super::combined(toy, ops, setting);
    toy.ops = ops;
    changed
}

fn plain() -> Setting {
    Setting::default()
}

/// `t = mul a, b; r = add t, c` with every input ready at once is one `madd`
/// (the pin's MUL+ADD -> MADD, 3 cycles against 4).
#[test]
fn a_multiply_feeding_an_add_is_fused() {
    let mut toy = Toy::new(vec![Op::Mul(10, 1, 2), Op::Add(11, 10, 3)], 3);
    assert!(combined(&mut toy, plain()));
    assert_eq!(toy.ops, vec![Op::Madd(11, 1, 2, 3)]);
}

/// A fusion slower than the pin's bound stays two instructions. The bound is
/// the add's depth (3, it waits for the multiply) plus the latencies of the
/// two instructions it replaces (3 + 1): a `madd` of 8 cycles loses, of 7 wins.
#[test]
fn a_fusion_that_lengthens_the_path_is_left() {
    let mut fast_enough = Toy::new(vec![Op::Mul(10, 1, 2), Op::Add(11, 10, 3)], 7);
    assert!(combined(&mut fast_enough, plain()));
    let mut toy = Toy::new(vec![Op::Mul(10, 1, 2), Op::Add(11, 10, 3)], 8);
    assert!(!combined(&mut toy, plain()));
    assert_eq!(toy.ops.len(), 2);
}

/// The add waits on a load (depth 10), the multiply does not. The bound is
/// 10 + (3 + 1) = 14; the `madd` reads the load 2 cycles late, so it starts at
/// 8 and a latency of 6 meets the bound (14) where 7 passes it (15).
#[test]
fn a_fusion_is_judged_by_the_late_operand_not_the_multiply() {
    let ops = vec![Op::Load(3), Op::Mul(10, 1, 2), Op::Add(11, 10, 3)];
    let mut as_fast = Toy::new(ops.clone(), 6);
    assert!(combined(&mut as_fast, plain()));
    let mut slower = Toy::new(ops, 7);
    assert!(!combined(&mut slower, plain()));
}

/// A slower replacement goes in where the block's critical path hides it. The
/// add's depth and the two latencies are 3 + 3 + 1, and it is ready 7 cycles
/// before the add that waits on the load: a `madd` of 14 fits, one of 15 does
/// not. The second product is judged on the block the first fusion left.
#[test]
fn a_slower_fusion_off_the_critical_path_is_made() {
    let ops = vec![
        Op::Mul(10, 1, 2),
        Op::Add(11, 10, 3),
        Op::Mul(12, 4, 5),
        Op::Add(13, 12, 6),
        Op::Load(7),
        Op::Add(8, 7, 7),
    ];
    let mut hidden = Toy::new(ops.clone(), 14);
    assert!(combined(&mut hidden, plain()));
    assert_eq!(hidden.ops, vec![Op::Madd(11, 1, 2, 3), Op::Madd(13, 4, 5, 6), Op::Load(7), Op::Add(8, 7, 7)]);
    assert!(!combined(&mut Toy::new(ops, 15), plain()));
}

/// The products go from before other instructions, and what is left keeps its
/// order.
#[test]
fn a_fusion_across_other_instructions_keeps_their_order() {
    let ops = vec![Op::Mul(10, 1, 2), Op::Load(3), Op::Mul(12, 4, 5), Op::Add(11, 10, 3), Op::Add(13, 12, 11)];
    let mut toy = Toy::new(ops, 3);
    assert!(combined(&mut toy, plain()));
    assert_eq!(toy.ops, vec![Op::Load(3), Op::Madd(11, 1, 2, 3), Op::Madd(13, 4, 5, 11)]);
}

/// A product something else reads is not fused (`canCombine` wants one use).
#[test]
fn a_product_with_two_readers_is_not_fused() {
    let mut toy = Toy::new(vec![Op::Mul(10, 1, 2), Op::Add(11, 10, 3), Op::Add(12, 10, 4)], 3);
    assert!(!combined(&mut toy, plain()));
    assert_eq!(toy.ops.len(), 3);
}

/// When the block is optimized for size the shorter sequence goes in even
/// where it is slower.
#[test]
fn a_block_optimized_for_size_takes_the_shorter_sequence() {
    let mut toy = Toy::new(vec![Op::Mul(10, 1, 2), Op::Add(11, 10, 3)], 8);
    assert!(!combined(&mut Toy::new(toy.ops.clone(), 8), plain()));
    assert!(combined(&mut toy, Setting { optimize_for_size: true, in_loop: false }));
    assert_eq!(toy.ops, vec![Op::Madd(11, 1, 2, 3)]);
}

/// `MustReduceDepth` needs the new root strictly shallower: with the
/// accumulator read on time the depths are equal (the add waits on the load
/// either way) and the pattern is left; read 2 cycles late it is shallower.
#[test]
fn a_pattern_that_must_reduce_depth_is_left_when_depth_is_equal() {
    let ops = vec![Op::Load(3), Op::Mul(10, 1, 2), Op::Add(11, 10, 3)];
    let mut equal = Toy::new(ops.clone(), 3);
    equal.accumulator_advance = 0;
    equal.must_reduce_depth = true;
    assert!(!combined(&mut equal, plain()));
    let mut shallower = Toy::new(ops, 3);
    shallower.must_reduce_depth = true;
    assert!(combined(&mut shallower, plain()));
}
