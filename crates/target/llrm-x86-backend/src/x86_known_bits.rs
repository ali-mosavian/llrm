//! `X86TargetLowering::computeKnownBitsForTargetNode` for the nodes whose
//! rule is a few lines (the shuffles and the bitcast are in the shared walk).
//!
//! DEVIATE X86-KNOWN-BITS-REST (owner x86-m64, exit 2026-12-31): the rest of
//! the pin's function is not ported: PEXTRB, PEXTRW, BSF, BSR, PSADBW, PCMPEQ,
//! PCMPGT, PACKUS, PSHUFB, VBROADCAST, VPMADDWD, VPMADDUBSW, BEXTR, BEXTRI,
//! BZHI, the VTRUNC and CVT families, and the target shuffles other than
//! UNPCKL/UNPCKH. Each is unknown here; the cost is only the fold it lets
//! through.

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
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use llrm_codegen::backend::selectiondag::builder::LoweringNodes;
    use llrm_codegen::backend::selectiondag::dag::DagConfig;
    use llrm_codegen::backend::selectiondag::known_bits::known_bits;
    use llrm_codegen::backend::selectiondag::*;

    use super::*;

    fn dag() -> SelectionDAG {
        SelectionDAG::new(DagConfig { nodes: crate::nodes::nodes(), ..DagConfig::default() })
    }

    fn bits(
        dag: &SelectionDAG,
        node: SDValue,
    ) -> (u128, u128) {
        let known = known_bits(dag, node);
        (known.zero, known.one)
    }

    /// Each rule below was unknown (`zero == one == 0`) before the hook: the
    /// folds that read a mask, a count or a product off these nodes missed.
    #[test]
    fn a_movmsk_has_no_bits_above_its_lanes() {
        let mut dag = dag();
        let v = dag.get_register(EVT::vector(MVT::I32, 4), 5);
        let node = dag.get_node(pin::MOVMSK, EVT::I32, &[v]);
        assert_eq!(bits(&dag, node), (!0xfu128 & 0xffff_ffff, 0));
    }

    #[test]
    fn a_target_and_has_the_bits_both_operands_have() {
        let mut dag = dag();
        let x = dag.get_register(EVT::I32, 5);
        let ff = dag.get_constant(0xff, EVT::I32);
        let node = dag.get_node(pin::AND, EVT::I32, &[x, ff]);
        assert_eq!(bits(&dag, node), (0xffff_ff00, 0));
    }

    #[test]
    fn an_andnp_clears_where_its_first_operand_is_one() {
        let mut dag = dag();
        let mask = dag.get_constant(0xff00, EVT::I32);
        let y = dag.get_register(EVT::I32, 5);
        let node = dag.get_node(pin::ANDNP, EVT::I32, &[mask, y]);
        assert_eq!(bits(&dag, node), (0xff00, 0));
    }

    #[test]
    fn a_mul_imm_by_a_multiple_of_four_has_two_zero_low_bits() {
        let mut dag = dag();
        let x = dag.get_register(EVT::I32, 5);
        let by = dag.get_constant(4, EVT::I32);
        let node = dag.get_node(pin::MUL_IMM, EVT::I32, &[x, by]);
        assert_eq!(bits(&dag, node).0 & 0b11, 0b11);
    }

    #[test]
    fn a_pmuludq_of_known_low_halves_is_their_product() {
        let mut dag = dag();
        let v2 = EVT::vector(MVT::I64, 2);
        let lane = dag.get_constant(0x1_0000_0004, EVT::I64);
        let both = dag.get_node(ISD::BuildVector, v2, &[lane, lane]);
        let node = dag.get_node(pin::PMULUDQ, v2, &[both, both]);
        assert_eq!(bits(&dag, node), (!16u128 & u128::from(u64::MAX), 16));
    }

    #[test]
    fn a_cmov_has_the_bits_both_arms_have() {
        let mut dag = dag();
        let (a, b) = (dag.get_constant(0xf0, EVT::I32), dag.get_constant(0xf1, EVT::I32));
        let cc = dag.get_constant(4, EVT::I8);
        let flags = dag.get_register(EVT::I32, 6);
        let node = dag.get_node(pin::CMOV, EVT::I32, &[a, b, cc, flags]);
        assert_eq!(bits(&dag, node), (!0xf1u128 & 0xffff_ffff, 0xf0));
    }

    #[test]
    fn without_the_hook_these_nodes_are_unknown() {
        let mut dag = SelectionDAG::new(DagConfig {
            nodes: LoweringNodes { known_bits: None, ..crate::nodes::nodes() },
            ..DagConfig::default()
        });
        let x = dag.get_register(EVT::I32, 5);
        let ff = dag.get_constant(0xff, EVT::I32);
        let node = dag.get_node(pin::AND, EVT::I32, &[x, ff]);
        assert_eq!(bits(&dag, node), (0, 0));
    }
}
