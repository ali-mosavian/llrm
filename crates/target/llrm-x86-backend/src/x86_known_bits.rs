//! `X86TargetLowering::computeKnownBitsForTargetNode` for the nodes whose
//! rule is a few lines (the shuffles and the bitcast are in the shared walk).
//!
//! A hook sees every lane of an operand, not the pin's demanded ones: a shuffle
//! or `PEXTRW` has what all source lanes share.
//!
//! DEVIATE X86-KNOWN-BITS-REST (owner x86-m64, exit 2027-03-31): the rest of
//! the pin's function is not ported: PEXTRB, PSADBW, PACKUS, PSHUFB,
//! VBROADCAST, VPMADDWD, VPMADDUBSW, BEXTR, BEXTRI, BZHI, the VTRUNC and CVT
//! families, and the target shuffles other than UNPCKL, UNPCKH, PSHUFD and
//! VZEXT_MOVL. No compile of the QB or C corpus asks about any of them
//! (2026-12-26: m64 and m32 -Os, -O2, -O3, m16 -O2, every query logged).

use llrm_codegen::backend::selectiondag::SDValue;
use llrm_codegen::backend::selectiondag::dag::SelectionDAG;
use llrm_codegen::backend::selectiondag::known_bits::KnownBits;

use super::x86_lowering::x86isd as pin;

fn mask(bits: u32) -> u128 {
    if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 }
}

pub fn known_bits_for_target_node(
    dag: &SelectionDAG,
    value: SDValue,
    operand: &dyn Fn(usize) -> KnownBits,
) -> Option<KnownBits> {
    let opcode = dag.opcode(value);
    let width = dag.value_type(value).size_in_bits();
    let lane_width =
        if dag.value_type(value).is_vector() { dag.value_type(value).element().size_in_bits() } else { width };
    let all = mask(lane_width);
    match opcode {
        // `Known.Zero.setBitsFrom(NumLoBits)`.
        pin::MOVMSK => {
            let lanes = dag.value_type(dag.operand(value, 0)).lanes();
            Some(KnownBits { zero: all & !mask(lanes), one: 0, width })
        }
        pin::AND if value.res == 0 => {
            let (rhs, lhs) = (operand(1), operand(0));
            Some(KnownBits { zero: lhs.zero | rhs.zero, one: lhs.one & rhs.one, width })
        }
        // `ANDNP = ~X & Y`.
        pin::ANDNP => {
            let (y, x) = (operand(1), operand(0));
            Some(KnownBits { zero: (y.zero | x.one) & all, one: y.one & x.zero, width })
        }
        // The word at the index, zero extended.
        pin::PEXTRW => {
            let word = mask(dag.value_type(dag.operand(value, 0)).element().size_in_bits());
            let source = operand(0);
            Some(KnownBits { zero: (source.zero & word) | (all & !word), one: source.one & word, width })
        }
        // Each lane is a lane of the source.
        pin::PSHUFD => Some(operand(0)),
        // Each lane is the source's first or zero.
        pin::VZEXT_MOVL => Some(KnownBits { one: 0, ..operand(0) }),
        // All ones or all zeros, where the operands decide it.
        pin::PCMPEQ | pin::PCMPGT => {
            let (rhs, lhs) = (operand(1), operand(0));
            let holds = if opcode == pin::PCMPEQ { lhs.eq(rhs) } else { lhs.sgt(rhs) };
            holds.map(
                |holds| if holds { KnownBits::constant(all, lane_width) } else { KnownBits::constant(0, lane_width) },
            )
        }
        pin::MUL_IMM => Some(operand(1).mul(operand(0))),
        // The product of the low halves of each lane.
        pin::PMULUDQ => {
            let half = lane_width / 2;
            let low = |k: KnownBits| KnownBits {
                zero: (k.zero & mask(half)) | (all & !mask(half)),
                one: k.one & mask(half),
                width: lane_width,
            };
            Some(low(operand(1)).mul(low(operand(0))))
        }
        // Only what both arms share.
        pin::CMOV if value.res == 0 => Some(operand(1).intersect(operand(0))),
        // A bit index: below `width`. A zero source leaves the pass-through,
        // unless (`bsf`) a set bit bounds the index.
        pin::BSF | pin::BSR if value.res == 0 => {
            let index = KnownBits { zero: all & !mask(width.ilog2()), one: 0, width };
            let source = operand(1);
            let pass_through = !dag.is_undef(dag.operand(value, 0));
            Some(if opcode == pin::BSF && source.one != 0 {
                let lowest = source.one.trailing_zeros();
                KnownBits { zero: index.zero | (all & !mask(u32::BITS - lowest.leading_zeros())), ..index }
            } else if pass_through && source.one == 0 {
                index.intersect(operand(0))
            } else {
                index
            })
        }
        _ => None,
    }
}
