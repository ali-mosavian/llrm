//! `btst #k,Dn` and `btst #k,<mem>`: the immediate forms of the bit test.
//!
//! DEVIATE M68K-BTST-IMM (owner m68k-lsr-addressing, exit none): the pin's
//! immediate patterns (`MxBITPatR`, `MxBITPatM`, `M68kInstrBits.td`) emit no
//! `EmitConvertToTarget`, so a constant bit number reaches the printer as a
//! register and `llc` stops with "Unknown immediate kind" (seen on
//! `(x >> 5) & 1 != 0`). A bit number built as a `TargetConstant` matches the
//! register patterns untouched; [`immediate_bit_numbers`] morphs each such
//! node into its immediate form, as `X86DAGToDAGISel::PostprocessISelDAG`
//! rewrites selected nodes.

use llrm_codegen::backend::selectiondag::SDValue as Value;
use llrm_codegen::backend::selectiondag::SelectionDAG;
use llrm_codegen::backend::selectiondag::dagisel_adapter::DagisAdapter;
use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::mvt::EVT;
use llrm_dagisel::dag::{Dag, SDValue};

use super::generated::ids::opcode::*;
use super::short::reachable_nodes;

/// Each register-numbered form and its immediate form, as `MxBITPatR` and
/// `MxBITPatM` pair them.
const FORMS: [(u16, u16); 8] = [
    (BTST32dd, BTST32di),
    (BTST8qd, BTST8qi),
    (BTST8kd, BTST8ki),
    (BTST8jd, BTST8ji),
    (BTST8od, BTST8oi),
    (BTST8ed, BTST8ei),
    (BTST8pd, BTST8pi),
    (BTST8fd, BTST8fi),
];

/// After the selector: each register-numbered bit test whose bit number is a
/// `TargetConstant` becomes its immediate form, in place.
pub fn immediate_bit_numbers(dag: &mut SelectionDAG) {
    let nodes = reachable_nodes(dag);
    let mut adapter = DagisAdapter::new(dag);
    for node in nodes {
        let data = adapter.dag.node(Value { node, res: 0 });
        let Some(&(_, immediate)) =
            FORMS.iter().find(|(register, _)| data.opcode == ISD::Machine(u32::from(*register)))
        else {
            continue;
        };
        // The bit number is the last operand but the chain and glue: after
        // the register or the address's operands the bit is read from.
        let Some(&bit) = data.ops.iter().rev().find(|op| {
            let kind = adapter.dag.value_type(**op);
            kind != EVT::OTHER && kind != EVT::GLUE
        }) else {
            continue;
        };
        if adapter.dag.node(bit).opcode != ISD::TargetConstant {
            continue;
        }
        let operands: Vec<_> = (0..adapter.num_operands(node)).map(|index| adapter.operand(node, index)).collect();
        let vts: Vec<_> =
            (0..adapter.num_values(node)).map(|res| adapter.value_type(SDValue { node, res: res as u8 })).collect();
        super::local::morph(&mut adapter, node, immediate, &vts, &operands);
    }
}
