//! A one-lane vector no register holds is its element (`TypeScalarizeVector`):
//! the pin's `ScalarizeVectorResult` and `ScalarizeVectorOperand`.
//!
//! # How it works
//! A target with no vector register halves every vector down to one lane
//! ([`super::vector`]); the node that makes such a value makes a scalar, kept
//! in `TypeLegalizer::scalarized` (the pin's `ScalarizedVectors`), and a node
//! that reads one reads the scalar. A compare makes a lane of all ones or all
//! zeros, as a vector compare does.
//!
//! # Translated
//! `ScalarizeVecRes_BUILD_VECTOR`, `_LOAD`, `_BinOp`, `_TernaryOp`,
//! `_UnaryOp`, `_SETCC`, `_VSELECT`, `_SELECT`, `_INSERT_VECTOR_ELT`,
//! `_EXTRACT_SUBVECTOR`, `_BITCAST`, `_SCALAR_TO_VECTOR`, `_VECTOR_SHUFFLE`;
//! `ScalarizeVecOp_STORE`, `_EXTRACT_VECTOR_ELT`, `_CONCAT_VECTORS`,
//! `_VECREDUCE`, `_BITCAST`, all of
//! [LegalizeVectorTypes.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeVectorTypes.cpp).
//! The others are refused by name ([`LegalizeError::Unsupported`]).

use llrm_sdag::lowering::TypeAction;

use super::vector::{is_conversion, is_elementwise, is_extend};
use super::{LegalizeError, SDValue, TypeLegalizer};
use crate::backend::selectiondag::dag::{MemInfo, NodeData};
use crate::backend::selectiondag::isd::ISD;
use crate::backend::selectiondag::mvt::EVT;

impl TypeLegalizer<'_> {
    /// `GetScalarizedVector`.
    pub(super) fn scalar(
        &self,
        value: SDValue,
    ) -> SDValue {
        let value = self.remap(value);
        *self.scalarized.get(&value).expect("operand scalarized before its user")
    }

    /// The only lane of `value`: the scalar made of it where its type is
    /// scalarized, an extraction where it is legalized otherwise.
    fn lane_zero(
        &mut self,
        value: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(value);
        if self.action(vt) == TypeAction::ScalarizeVector {
            return self.scalar(value);
        }
        let zero = self.dag.get_constant(0, EVT::I64);
        self.dag.get_node(ISD::ExtractElement, vt.element(), &[value, zero])
    }

    /// `value` at `vt`, an integer narrowed or widened: a `BUILD_VECTOR`
    /// operand may be wider than its lane.
    fn fitted(
        &mut self,
        value: SDValue,
        vt: EVT,
    ) -> SDValue {
        let from = self.dag.value_type(value);
        if from == vt {
            return value;
        }
        let op = if from.size_in_bits() > vt.size_in_bits() { ISD::Truncate } else { ISD::AnyExtend };
        self.dag.get_node(op, vt, &[value])
    }

    /// `getNode(BITCAST)`: nothing where the type is already `vt`.
    fn recast(
        &mut self,
        value: SDValue,
        vt: EVT,
    ) -> SDValue {
        if self.dag.value_type(value) == vt { value } else { self.dag.get_node(ISD::BitCast, vt, &[value]) }
    }

    /// `ScalarizeVectorResult`.
    pub(super) fn scalarize_vector_result(
        &mut self,
        value: SDValue,
    ) -> Result<(), LegalizeError> {
        let vt = self.dag.value_type(value);
        let element = vt.element();
        let op = self.dag.opcode(value);
        let unsupported = |what| LegalizeError::Unsupported { op, ty: vt, what };
        let flags = self.dag.node(value).flags;
        let ops = self.dag.node(value).ops.clone();
        let result = match op {
            ISD::Undef | ISD::Poison => self.dag.get_undef(element),
            ISD::BuildVector | ISD::ScalarToVector => self.fitted(ops[0], element),
            ISD::InsertVectorElt => self.fitted(ops[1], element),
            ISD::Load => {
                let NodeData::Mem(info) = self.dag.node(value).data else {
                    unreachable!("a load has a memory operand")
                };
                let mem_vt = if info.ext.is_some() { info.mem_vt.element() } else { element };
                let load = self.dag.get_load(element, ops[0], ops[1], MemInfo { mem_vt, ..info });
                self.replace_value_with(SDValue { node: value.node, res: 1 }, SDValue { node: load.node, res: 1 });
                load
            }
            op if is_elementwise(op) => {
                let scalars: Vec<SDValue> = ops.iter().map(|&operand| self.lane_zero(operand)).collect();
                self.dag.get_node_flags(op, element, &scalars, flags)
            }
            op if is_conversion(op) || is_extend(op) => {
                let mut scalars = vec![self.lane_zero(ops[0])];
                scalars.extend_from_slice(&ops[1..]);
                self.dag.get_node_flags(op, element, &scalars, flags)
            }
            ISD::SetCC => {
                let (lhs, rhs) = (self.lane_zero(ops[0]), self.lane_zero(ops[1]));
                let bit = self.dag.get_node_flags(ISD::SetCC, EVT::I1, &[lhs, rhs, ops[2]], flags);
                if element == EVT::I1 { bit } else { self.dag.get_node(ISD::SignExtend, element, &[bit]) }
            }
            ISD::VSelect => {
                let mask = self.lane_zero(ops[0]);
                let condition = self.fitted(mask, EVT::I1);
                let (then, other) = (self.lane_zero(ops[1]), self.lane_zero(ops[2]));
                self.dag.get_node(ISD::Select, element, &[condition, then, other])
            }
            ISD::Select => {
                let (then, other) = (self.lane_zero(ops[1]), self.lane_zero(ops[2]));
                self.dag.get_node(ISD::Select, element, &[ops[0], then, other])
            }
            ISD::ExtractSubvector => self.dag.get_node(ISD::ExtractElement, element, &[ops[0], ops[1]]),
            ISD::BitCast => {
                // an input of more lanes stays whole: its operand step joins
                // them
                let input = self.dag.value_type(ops[0]);
                let from = if input.is_vector() && input.lanes() == 1 { self.scalar(ops[0]) } else { ops[0] };
                self.recast(from, element)
            }
            ISD::VectorShuffle => match self.dag.shuffle_mask(value)[0] {
                0 => self.lane_zero(ops[0]),
                1 => self.lane_zero(ops[1]),
                _ => self.dag.get_undef(element),
            },
            _ => return Err(unsupported("scalarized result")),
        };
        let key = self.remap(value);
        let result = self.analyze_new_value(result);
        self.scalarized.insert(key, result);
        Ok(())
    }

    /// `ScalarizeVectorOperand`. True when the node was updated in place.
    pub(super) fn scalarize_vector_operand(
        &mut self,
        n: u32,
        at: usize,
    ) -> Result<bool, LegalizeError> {
        let node = SDValue { node: n, res: 0 };
        let op = self.dag.opcode(node);
        let operand = self.dag.operand(node, at);
        let unsupported = |what| LegalizeError::Unsupported { op, ty: self.dag.value_type(operand), what };
        let result = match op {
            ISD::Store if at == 1 => {
                let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 2));
                let NodeData::Mem(info) = self.dag.node(node).data else {
                    unreachable!("a store has a memory operand")
                };
                if info.mem_vt != self.dag.value_type(operand) {
                    return Err(unsupported("scalarized truncating store"));
                }
                let value = self.scalar(operand);
                let mem_vt = self.dag.value_type(operand).element();
                self.dag.get_store(chain, value, ptr, MemInfo { mem_vt, ..info })
            }
            ISD::ExtractElement if at == 0 => {
                let value = self.scalar(operand);
                let vt = self.dag.value_type(node);
                self.fitted(value, vt)
            }
            ISD::ConcatVectors => {
                let scalars: Vec<SDValue> =
                    self.dag.node(node).ops.clone().into_iter().map(|operand| self.scalar(operand)).collect();
                let vt = self.dag.value_type(node);
                self.dag.get_build_vector(vt, &scalars)
            }
            ISD::VecReduceAdd
            | ISD::VecReduceMul
            | ISD::VecReduceAnd
            | ISD::VecReduceOr
            | ISD::VecReduceXor
            | ISD::VecReduceSMax
            | ISD::VecReduceSMin
            | ISD::VecReduceUMax
            | ISD::VecReduceUMin => {
                let value = self.scalar(operand);
                let vt = self.dag.value_type(node);
                self.fitted(value, vt)
            }
            ISD::BitCast => {
                let value = self.scalar(operand);
                let vt = self.dag.value_type(node);
                self.recast(value, vt)
            }
            _ => return Err(unsupported("scalarized operand")),
        };
        if result.node == n {
            return Ok(true);
        }
        self.replace_value_with(node, result);
        Ok(false)
    }
}
