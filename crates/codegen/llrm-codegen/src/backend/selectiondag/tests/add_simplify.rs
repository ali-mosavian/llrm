use super::super::dag_combiner::{CombineLevel, DagCombiner, NoCombines};
use super::*;

const SAMPLES: [u32; 8] = [0, 1, 7, 0xF0, 0xFF, 0x0FF0, 0x8000_0000, 0xFFFF_FFFF];

/// The value of `v` when register 5 holds `x` and register 6 holds `y`.
fn eval(
    dag: &SelectionDAG,
    v: SDValue,
    (x, y): (u32, u32),
) -> u32 {
    let arg = |i: usize| eval(dag, dag.operand(v, i), (x, y));
    match dag.opcode(v) {
        ISD::Register => match dag.node(v).data {
            NodeData::Register(5) => x,
            _ => y,
        },
        ISD::Constant => dag.constant(v).unwrap() as u32,
        ISD::Add => arg(0).wrapping_add(arg(1)),
        ISD::Sub => arg(0).wrapping_sub(arg(1)),
        ISD::Xor => arg(0) ^ arg(1),
        ISD::And => arg(0) & arg(1),
        ISD::Or => arg(0) | arg(1),
        other => panic!("unexpected {other:?}"),
    }
}

/// `build(x, y)` combined, with the value of the original and of the folded
/// DAG checked for every pair of samples.
fn combined(build: impl FnOnce(&mut SelectionDAG, SDValue, SDValue) -> SDValue) -> (SelectionDAG, SDValue) {
    let mut dag = dag();
    let (x, y) = (dag.get_register(EVT::I32, 5), dag.get_register(EVT::I32, 6));
    let root = build(&mut dag, x, y);
    dag.set_root(root);
    let values = |dag: &SelectionDAG, root| -> Vec<u32> {
        SAMPLES.iter().flat_map(|&p| SAMPLES.iter().map(move |&q| (p, q))).map(|pair| eval(dag, root, pair)).collect()
    };
    let original = values(&dag, root);
    DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).run();
    let root = dag.get_root();
    assert_eq!(original, values(&dag, root), "the fold changed the value");
    (dag, root)
}

fn k(
    dag: &mut SelectionDAG,
    value: u128,
) -> SDValue {
    dag.get_constant(value, EVT::I32)
}

/// `(add (add x, 3), 4)` stayed two adds; `(add (sub x, 3), 4)` too.
#[test]
fn constants_merge_through_an_add_and_a_sub() {
    let (dag, root) = combined(|dag, x, _| {
        let (a, b) = (k(dag, 3), k(dag, 4));
        let inner = dag.get_node(ISD::Add, EVT::I32, &[x, a]);
        dag.get_node(ISD::Add, EVT::I32, &[inner, b])
    });
    assert_eq!(dag.constant(dag.operand(root, 1)), Some(7));
    let (dag, root) = combined(|dag, x, _| {
        let (a, b) = (k(dag, 3), k(dag, 4));
        let inner = dag.get_node(ISD::Sub, EVT::I32, &[x, a]);
        dag.get_node(ISD::Add, EVT::I32, &[inner, b])
    });
    assert_eq!(dag.constant(dag.operand(root, 1)), Some(1));
}

/// `x + ~x` is -1; a constant on the left moves right.
#[test]
fn a_value_and_its_complement_sum_to_all_ones() {
    let (dag, root) = combined(|dag, x, _| {
        let ones = k(dag, 0xFFFF_FFFF);
        let not = dag.get_node(ISD::Xor, EVT::I32, &[x, ones]);
        dag.get_node(ISD::Add, EVT::I32, &[not, x])
    });
    assert_eq!(dag.constant(root), Some(0xFFFF_FFFF));
    let (dag, root) = combined(|dag, x, _| {
        let c = k(dag, 9);
        dag.get_node(ISD::Add, EVT::I32, &[c, x])
    });
    assert_eq!(dag.constant(dag.operand(root, 1)), Some(9));
}

/// `y + (0 - x)` is `y - x`; `x + (b - x)` is `b`; `(a - b) + (c - a)` is
/// `c - b`.
#[test]
fn an_add_of_a_negation_or_a_sub_of_the_other_side_simplifies() {
    let (dag, root) = combined(|dag, x, y| {
        let zero = k(dag, 0);
        let neg = dag.get_node(ISD::Sub, EVT::I32, &[zero, x]);
        dag.get_node(ISD::Add, EVT::I32, &[y, neg])
    });
    assert_eq!(dag.opcode(root), ISD::Sub);
    let (dag, root) = combined(|dag, x, y| {
        let diff = dag.get_node(ISD::Sub, EVT::I32, &[y, x]);
        dag.get_node(ISD::Add, EVT::I32, &[x, diff])
    });
    assert_eq!(dag.node(root).data, NodeData::Register(6));
    let (dag, root) = combined(|dag, x, y| {
        let one = k(dag, 1);
        let ab = dag.get_node(ISD::Sub, EVT::I32, &[x, y]);
        let ca = dag.get_node(ISD::Sub, EVT::I32, &[one, x]);
        dag.get_node(ISD::Add, EVT::I32, &[ab, ca])
    });
    assert_eq!(dag.opcode(root), ISD::Sub);
    assert_eq!(dag.constant(dag.operand(root, 0)), Some(1));
}

/// `x + (1 - y)` stayed as it was and a compare of it with 1 kept the add
/// (x_rle -O2: `neg; lea; cmp edx, 1; sete` where the pin has `cmp; sete`).
#[test]
fn a_one_use_constant_minus_y_is_hoisted_out_of_an_add() {
    for left in [true, false] {
        let (dag, root) = combined(|dag, x, y| {
            let one = k(dag, 1);
            let sub = dag.get_node(ISD::Sub, EVT::I32, &[one, y]);
            let (a, b) = if left { (x, sub) } else { (sub, x) };
            dag.get_node(ISD::Add, EVT::I32, &[a, b])
        });
        assert_eq!(dag.opcode(root), ISD::Add);
        assert_eq!(dag.opcode(dag.operand(root, 0)), ISD::Sub);
        assert_eq!(dag.constant(dag.operand(root, 1)), Some(1));
    }
}

/// word_compare_branches -O3 (x86-64): `(add (or x, 0x13000), 0xd00)` with `x &
/// 0xff` stayed an `or` and an `add` (the pin makes one `add 0x13d00`): the
/// constant of an add-like `or` folds into the add.
#[test]
fn a_constant_folds_through_an_add_like_or_and_a_sign_bit_xor() {
    let (dag, root) = combined(|dag, x, _| {
        let (mask, c0, c1) = (k(dag, 0xFF), k(dag, 0x13000), k(dag, 0xD00));
        let low = dag.get_node(ISD::And, EVT::I32, &[x, mask]);
        let or = dag.get_node(ISD::Or, EVT::I32, &[low, c0]);
        dag.get_node(ISD::Add, EVT::I32, &[or, c1])
    });
    assert_eq!(dag.opcode(root), ISD::Add);
    assert_eq!(dag.constant(dag.operand(root, 1)), Some(0x13D00));
    let (dag, root) = combined(|dag, x, _| {
        let (sign, c1) = (k(dag, 0x8000_0000), k(dag, 5));
        let xor = dag.get_node(ISD::Xor, EVT::I32, &[x, sign]);
        dag.get_node(ISD::Add, EVT::I32, &[xor, c1])
    });
    assert_eq!(dag.opcode(root), ISD::Add);
    assert_eq!(dag.constant(dag.operand(root, 1)), Some(0x8000_0005));
    // An or whose operands may share bits is not an add.
    let (dag, root) = combined(|dag, x, _| {
        let (c0, c1) = (k(dag, 0x13000), k(dag, 0xD00));
        let or = dag.get_node(ISD::Or, EVT::I32, &[x, c0]);
        dag.get_node(ISD::Add, EVT::I32, &[or, c1])
    });
    assert_eq!(dag.opcode(dag.operand(root, 0)), ISD::Or);
}

/// `(x + 3) - y` kept its constant inside the subtraction where the target did
/// not ask (m16, arm64, 6502, wasm), away from the add or displacement that
/// would take it.
#[test]
fn a_constant_leaves_a_subtraction_by_default() {
    let shapes: [(ISD, bool, bool, u128); 3] = [
        // (x + 3) - y, y - (x + 3), (x - 3) - y
        (ISD::Add, true, false, 3),
        (ISD::Add, true, true, 0xFFFF_FFFD),
        (ISD::Sub, true, false, 0xFFFF_FFFD),
    ];
    for (op, constant_right, swapped, expected) in shapes {
        let (dag, root) = subtraction(op, constant_right, swapped);
        assert_eq!(
            (dag.opcode(root), dag.constant(dag.operand(root, 1))),
            (ISD::Add, Some(expected)),
            "{op:?} {swapped}"
        );
    }
    // (3 - x) - y is 3 - (x + y).
    let (dag, root) = subtraction(ISD::Sub, false, false);
    assert_eq!((dag.opcode(root), dag.constant(dag.operand(root, 0))), (ISD::Sub, Some(3)));
}

/// `op(x, 3)`, or `op(3, x)`, less `y`; or `y` less it.
fn subtraction(
    op: ISD,
    constant_right: bool,
    swapped: bool,
) -> (SelectionDAG, SDValue) {
    combined(|dag, x, y| {
        let three = k(dag, 3);
        let inner = dag.get_node(op, EVT::I32, &if constant_right { [x, three] } else { [three, x] });
        dag.get_node(ISD::Sub, EVT::I32, &if swapped { [y, inner] } else { [inner, y] })
    })
}
