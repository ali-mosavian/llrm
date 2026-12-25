use std::hash::{DefaultHasher, Hash, Hasher};

use super::*;

fn hash_of(op: &Opcode) -> u64 {
    let mut hasher = DefaultHasher::new();
    op.hash(&mut hasher);
    hasher.finish()
}

/// Forces a new variant to be added to `pairs`: no wildcard arm.
fn family(op: &Opcode) -> usize {
    match op {
        Opcode::Ret => 0,
        Opcode::Br => 1,
        Opcode::Switch => 2,
        Opcode::IndirectBr => 3,
        Opcode::Invoke(_) => 4,
        Opcode::Resume => 5,
        Opcode::Unreachable => 6,
        Opcode::FNeg => 7,
        Opcode::Binary(_) => 8,
        Opcode::Cast(_) => 9,
        Opcode::ExtractValue(_) => 10,
        Opcode::InsertValue(_) => 11,
        Opcode::ExtractElement => 12,
        Opcode::InsertElement => 13,
        Opcode::ShuffleVector(_) => 14,
        Opcode::Alloca { .. } => 15,
        Opcode::Load { .. } => 16,
        Opcode::Store { .. } => 17,
        Opcode::Atomic(_) => 18,
        Opcode::GetElementPtr { .. } => 19,
        Opcode::ICmp(_) => 20,
        Opcode::FCmp(_) => 21,
        Opcode::Phi => 22,
        Opcode::Select => 23,
        Opcode::VaArg => 24,
        Opcode::Freeze => 25,
        Opcode::Call(_) => 26,
        Opcode::LandingPad { .. } => 27,
    }
}

/// One `(value, equal rebuilt value, value differing in its payload or None)`
/// per variant family.
fn pairs() -> Vec<(Opcode, Opcode, Option<Opcode>)> {
    let types = crate::context::Context::default().types;
    let (void, i32_ty) = (types.void(), types.int(32));
    let call = |function_type, calling_convention| {
        crate::opcode::Shared::new(CallInfo {
            function_type,
            calling_convention,
            return_attrs: Vec::new(),
            argument_attrs: Vec::new(),
            attrs: Vec::new(),
            tail: Tail::None,
        })
    };
    let atomic = |align| AtomicInfo {
        kind: AtomicKind::Load,
        ordering: AtomicOrdering::Acquire,
        single_thread: false,
        volatile: false,
        align,
    };
    vec![
        (Opcode::Ret, Opcode::Ret, None),
        (Opcode::Br, Opcode::Br, None),
        (Opcode::Switch, Opcode::Switch, None),
        (Opcode::IndirectBr, Opcode::IndirectBr, None),
        (Opcode::Invoke(call(void, 0)), Opcode::Invoke(call(void, 0)), Some(Opcode::Invoke(call(void, 8)))),
        (Opcode::Resume, Opcode::Resume, None),
        (Opcode::Unreachable, Opcode::Unreachable, None),
        (Opcode::FNeg, Opcode::FNeg, None),
        (Opcode::Binary(BinaryOp::Add), Opcode::Binary(BinaryOp::Add), Some(Opcode::Binary(BinaryOp::Sub))),
        (Opcode::Cast(CastOp::ZExt), Opcode::Cast(CastOp::ZExt), Some(Opcode::Cast(CastOp::SExt))),
        (Opcode::ExtractValue(vec![0]), Opcode::ExtractValue(vec![0]), Some(Opcode::ExtractValue(vec![1]))),
        (Opcode::InsertValue(vec![0]), Opcode::InsertValue(vec![0]), Some(Opcode::InsertValue(vec![1]))),
        (Opcode::ExtractElement, Opcode::ExtractElement, None),
        (Opcode::InsertElement, Opcode::InsertElement, None),
        (Opcode::ShuffleVector(vec![0, 1]), Opcode::ShuffleVector(vec![0, 1]), Some(Opcode::ShuffleVector(vec![1, 0]))),
        (
            Opcode::Alloca { allocated: void, align: None, address_space: 0 },
            Opcode::Alloca { allocated: void, align: None, address_space: 0 },
            Some(Opcode::Alloca { allocated: i32_ty, align: None, address_space: 0 }),
        ),
        (
            Opcode::Load { align: Some(4), volatile: false },
            Opcode::Load { align: Some(4), volatile: false },
            Some(Opcode::Load { align: Some(4), volatile: true }),
        ),
        (
            Opcode::Store { align: Some(4), volatile: false },
            Opcode::Store { align: Some(4), volatile: false },
            Some(Opcode::Store { align: Some(8), volatile: false }),
        ),
        (Opcode::Atomic(atomic(None)), Opcode::Atomic(atomic(None)), Some(Opcode::Atomic(atomic(Some(4))))),
        (
            Opcode::GetElementPtr { source: void },
            Opcode::GetElementPtr { source: void },
            Some(Opcode::GetElementPtr { source: i32_ty }),
        ),
        (Opcode::ICmp(IntPredicate::Eq), Opcode::ICmp(IntPredicate::Eq), Some(Opcode::ICmp(IntPredicate::Ne))),
        (Opcode::FCmp(FloatPredicate::Oeq), Opcode::FCmp(FloatPredicate::Oeq), Some(Opcode::FCmp(FloatPredicate::Ogt))),
        (Opcode::Phi, Opcode::Phi, None),
        (Opcode::Select, Opcode::Select, None),
        (Opcode::VaArg, Opcode::VaArg, None),
        (Opcode::Freeze, Opcode::Freeze, None),
        (Opcode::Call(call(void, 0)), Opcode::Call(call(void, 0)), Some(Opcode::Call(call(void, 8)))),
        (
            Opcode::LandingPad { cleanup: false, clauses: vec![Clause::Catch] },
            Opcode::LandingPad { cleanup: false, clauses: vec![Clause::Catch] },
            Some(Opcode::LandingPad { cleanup: false, clauses: vec![Clause::Filter] }),
        ),
    ]
}

/// `Opcode::eq` is written by hand and `Hash` is derived: the two must agree,
/// or a set of opcodes loses equal values. Hash inequality is not asserted
/// (collisions are legal).
#[test]
fn equal_opcodes_hash_equal_and_differing_ones_compare_unequal() {
    let all = pairs();
    let mut seen = [false; 28];
    for (index, (value, rebuilt, other)) in all.iter().enumerate() {
        seen[family(value)] = true;
        assert_eq!(value, rebuilt, "{value:?} against its rebuilt twin");
        assert_eq!(hash_of(value), hash_of(rebuilt), "{value:?}: equal values, different hashes");
        if let Some(other) = other {
            assert_ne!(value, other, "{value:?} against a differing payload");
        }
        for (second, (x, _, _)) in all.iter().enumerate() {
            if index != second {
                assert_ne!(value, x, "{value:?} against another variant");
            }
        }
    }
    assert!(seen.iter().all(|&covered| covered), "a variant family has no row in `pairs`");
}
