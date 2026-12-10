//! Vectors no register holds are split in two (`TypeSplitVector`): the pin's
//! `SplitVectorResult` and `SplitVectorOperand`.
//!
//! # How it works
//! A value of an illegal vector type (`v4i64`) is carried as two values of its
//! half (`v2i64`), kept in `TypeLegalizer::split` (the pin's `SplitVectors`).
//! A node that makes such a value makes its halves
//! ([`TypeLegalizer::split_vector_result`]); a node that only reads one reads
//! the halves ([`TypeLegalizer::split_vector_operand`]): a store becomes two, a
//! conversion to a legal type is made on each half and the results are
//! concatenated.
//!
//! # Translated
//! `SplitVecRes_BUILD_VECTOR`, `SplitVecRes_INSERT_VECTOR_ELT` (a constant
//! index), `SplitVecRes_LOAD`, `SplitVecRes_BinOp`, `SplitVecRes_UnaryOp`,
//! `SplitVecRes_TernaryOp` (`fma`), `SplitVecOp_STORE`, `SplitVecOp_UnaryOp`,
//! `SplitVecOp_EXTRACT_VECTOR_ELT` (a constant index), `SplitVecOp_VECREDUCE`,
//! `SplitVecRes_CONCAT_VECTORS`, `SplitVecRes_EXTRACT_SUBVECTOR`,
//! `SplitVecOp_EXTRACT_SUBVECTOR` (a piece inside one half, or the high half),
//! `SplitVecRes_ExtendOp`, `SplitVecRes_SCALAR_TO_VECTOR`,
//! `SplitVecRes_BITCAST`, `SplitVecOp_BITCAST`, `SplitRes_Select`, all of
//! [LegalizeVectorTypes.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeVectorTypes.cpp).
//!
//! DEVIATE SV1 arm64 2026-12-31 (closes when ours is at or under the pin at Os
//! bytes and O3 instrs: class row CLASS-VLEG): a truncating store and the
//! other nodes of `SplitVectorResult`'s switch are refused by name
//! ([`LegalizeError::Unsupported`]).

use llrm_analysis::vectorutils::{ShuffleStep, process_shuffle_masks};
use llrm_sdag::lowering::TypeAction;

use super::{LegalizeError, SDValue, TypeLegalizer};
use crate::backend::selectiondag::dag::{MemInfo, NodeData};
use crate::backend::selectiondag::isd::ISD;
use crate::backend::selectiondag::mvt::{EVT, MVT};

/// `GetSplitDestVTs`: the two halves of a vector type.
fn split_dest(vt: EVT) -> Option<(EVT, EVT)> {
    let half = match vt {
        EVT::Simple(mvt) => EVT::Simple(MVT::vector(mvt.element()?, mvt.lanes()? / 2)?),
        // A vector with no `MVT` (`<64 x i32>`) halves into one that may have.
        EVT::Vector(element, lanes) if lanes > 1 && lanes % 2 == 0 => EVT::vector(element, lanes / 2),
        EVT::Vector(..) | EVT::Int(_) => return None,
    };
    Some((half, half))
}

/// The nodes of one result type and operands of that type: `SplitVecRes_BinOp`
/// and `SplitVecRes_TernaryOp`.
pub(super) fn is_elementwise(op: ISD) -> bool {
    matches!(
        op,
        ISD::Add
            | ISD::Sub
            | ISD::Mul
            | ISD::MulHS
            | ISD::MulHU
            | ISD::UDiv
            | ISD::SDiv
            | ISD::URem
            | ISD::SRem
            | ISD::And
            | ISD::Or
            | ISD::Xor
            | ISD::Shl
            | ISD::Srl
            | ISD::Sra
            | ISD::SMin
            | ISD::SMax
            | ISD::UMin
            | ISD::UMax
            | ISD::FAdd
            | ISD::FSub
            | ISD::FMul
            | ISD::FDiv
            | ISD::FMA
            | ISD::FNeg
            | ISD::Freeze
            | ISD::FAbs
            // `SplitVecRes_UnaryOp` and `WidenVecRes_Unary`'s integer nodes.
            | ISD::CtPop
            | ISD::CtLz
            | ISD::CtLzZeroPoison
            | ISD::CtTz
            | ISD::CtTzZeroPoison
            | ISD::BSwap
            | ISD::BitReverse
            | ISD::Abs
            | ISD::AbsMinPoison
            // `WidenVecRes_Binary`'s saturating arithmetic.
            | ISD::SAddSat
            | ISD::UAddSat
            | ISD::SSubSat
            | ISD::USubSat
    )
}

/// `SplitVecRes_ExtendOp`'s nodes.
pub(super) fn is_extend(op: ISD) -> bool {
    matches!(op, ISD::SignExtend | ISD::ZeroExtend | ISD::AnyExtend)
}

/// The conversions whose result type differs from the operand's
/// (`SplitVecRes_UnaryOp`, `SplitVecOp_UnaryOp`).
pub(super) fn is_conversion(op: ISD) -> bool {
    matches!(
        op,
        ISD::SIntToFp | ISD::UIntToFp | ISD::FpToSInt | ISD::FpToUInt | ISD::FpExtend | ISD::FpRound | ISD::Truncate
    )
}

impl TypeLegalizer<'_> {
    /// [`split_dest`], and the one-lane half of a target with no vector
    /// register, which no `MVT` names.
    fn halves(
        &self,
        vt: EVT,
    ) -> Option<(EVT, EVT)> {
        split_dest(vt).or_else(|| match self.tli.types.type_conversion(vt) {
            (TypeAction::SplitVector, half) => Some((half, half)),
            _ => None,
        })
    }

    /// `SelectionDAG::SplitVector`: the low half at lane 0 and the high half
    /// after it, both `EXTRACT_SUBVECTOR`.
    fn split_vector_of(
        &mut self,
        value: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        let (lo_vt, hi_vt) = self.halves(self.dag.value_type(value))?;
        let zero = self.dag.get_constant(0, EVT::I64);
        let high = self.dag.get_constant(u128::from(lo_vt.lanes()), EVT::I64);
        Some((
            self.dag.get_node(ISD::ExtractSubvector, lo_vt, &[value, zero]),
            self.dag.get_node(ISD::ExtractSubvector, hi_vt, &[value, high]),
        ))
    }

    /// `SplitVecRes_ExtendOp`: an extension by more than a doubling of the
    /// lane, of a legal source whose half is no type, is made in two steps
    /// first, so that the halves are legal.
    fn split_extend(
        &mut self,
        value: SDValue,
        lo_vt: EVT,
        hi_vt: EVT,
    ) -> Option<(SDValue, SDValue)> {
        let op = self.dag.opcode(value);
        let source = self.dag.operand(value, 0);
        let (src_vt, dest_vt) = (self.dag.value_type(source), self.dag.value_type(value));
        let flags = self.dag.node(value).flags;
        let (src_bits, dest_bits) = (src_vt.element().size_in_bits(), dest_vt.element().size_in_bits());
        // A source with no `MVT` (`v32i1`) is not legal: the generic split.
        if let EVT::Simple(src_mvt) = src_vt
            && src_vt.lanes() % 2 == 0
            && src_bits * 2 < dest_bits
        {
            // `widenIntegerVectorElementType`: a lane with no `MVT` (the `i2`
            // of a mask) is not a legal type, so the two steps are not taken.
            let new_src =
                MVT::integer(src_bits * 2).and_then(|lane| MVT::vector(lane, src_mvt.lanes()?)).map(EVT::Simple);
            // A half with no `MVT` (`v4i8`) is not a legal type.
            let split_src = MVT::vector(src_mvt.element()?, src_mvt.lanes()? / 2).map(EVT::Simple);
            let split_lo = new_src.and_then(|new_src| split_dest(new_src)).map(|(lo, _)| lo);
            let legal = |this: &Self, vt: EVT| this.action(vt) == TypeAction::Legal;
            if let (Some(new_src), Some(split_lo)) = (new_src, split_lo)
                && legal(self, src_vt)
                && !split_src.is_some_and(|half| legal(self, half))
                && legal(self, new_src)
                && legal(self, split_lo)
            {
                let widened = self.dag.get_node_flags(op, new_src, &[source], flags);
                let (lo, hi) = self.split_vector_of(widened)?;
                return Some((
                    self.dag.get_node_flags(op, lo_vt, &[lo], flags),
                    self.dag.get_node_flags(op, hi_vt, &[hi], flags),
                ));
            }
        }
        // The generic split (`SplitVecRes_UnaryOp`).
        let (lo, hi) = if self.action(src_vt) == TypeAction::SplitVector {
            self.split_vector(source)
        } else {
            self.split_vector_of(source)?
        };
        Some((self.dag.get_node_flags(op, lo_vt, &[lo], flags), self.dag.get_node_flags(op, hi_vt, &[hi], flags)))
    }

    /// `GetSplitOp`: the halves of an operand, those the legalizer made where
    /// its type splits and extractions where it does not.
    fn split_operand(
        &mut self,
        value: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        if self.action(self.dag.value_type(value)) == TypeAction::SplitVector {
            Some(self.split_vector(value))
        } else {
            self.split_vector_of(value)
        }
    }

    /// `SplitVecRes_SETCC`: a compare of each half of the operands, into the
    /// halves of the result type.
    fn split_setcc(
        &mut self,
        setcc: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        let (lo_vt, hi_vt) = self.halves(self.dag.value_type(setcc))?;
        let (lhs, rhs, cc) = (self.dag.operand(setcc, 0), self.dag.operand(setcc, 1), self.dag.operand(setcc, 2));
        let flags = self.dag.node(setcc).flags;
        let (ll, lh) = self.split_operand(lhs)?;
        let (rl, rh) = self.split_operand(rhs)?;
        Some((
            self.dag.get_node_flags(ISD::SetCC, lo_vt, &[ll, rl, cc], flags),
            self.dag.get_node_flags(ISD::SetCC, hi_vt, &[lh, rh, cc], flags),
        ))
    }

    /// `SplitRes_Select` of a `VSELECT`: the halves of the arms, and of the
    /// mask by whichever way costs least.
    fn split_vselect(
        &mut self,
        select: SDValue,
        lo_vt: EVT,
        hi_vt: EVT,
    ) -> Option<(SDValue, SDValue)> {
        let (then, other, cond) =
            (self.dag.operand(select, 1), self.dag.operand(select, 2), self.dag.operand(select, 0));
        let (ll, lh) = self.split_operand(then)?;
        let (rl, rh) = self.split_operand(other)?;
        let cond_vt = self.dag.value_type(cond);
        let (cl, ch) = if let Some(mask) = self.widen_vselect_mask(select) {
            self.split_vector_of(mask)?
        } else if self.action(cond_vt) == TypeAction::SplitVector {
            self.split_vector(cond)
        } else if self.dag.opcode(cond) == ISD::SetCC {
            // Two narrow compares beat splitting a wide result, unless the
            // compare already makes this `i1` vector from a legal operand.
            let operand_vt = self.dag.value_type(self.dag.operand(cond, 0));
            if cond_vt.element() == EVT::I1
                && self.action(operand_vt) == TypeAction::Legal
                && self.tli.types.set_cc_result_type(operand_vt) == cond_vt
            {
                self.split_vector_of(cond)?
            } else {
                self.split_setcc(cond)?
            }
        } else {
            self.split_vector_of(cond)?
        };
        Some((
            self.dag.get_node(ISD::VSelect, lo_vt, &[cl, ll, rl]),
            self.dag.get_node(ISD::VSelect, hi_vt, &[ch, lh, rh]),
        ))
    }

    /// `GetSplitVector`.
    fn split_vector(
        &self,
        value: SDValue,
    ) -> (SDValue, SDValue) {
        let value = self.remap(value);
        *self.split.get(&value).expect("operand split before its user")
    }

    /// `SetSplitVector`.
    fn set_split_vector(
        &mut self,
        value: SDValue,
        lo: SDValue,
        hi: SDValue,
    ) {
        let value = self.remap(value);
        let (lo, hi) = (self.analyze_new_value(lo), self.analyze_new_value(hi));
        self.split.insert(value, (lo, hi));
    }

    /// `SplitVectorResult`.
    pub(super) fn split_vector_result(
        &mut self,
        value: SDValue,
    ) -> Result<(), LegalizeError> {
        let vt = self.dag.value_type(value);
        let op = self.dag.opcode(value);
        let unsupported = |what| LegalizeError::Unsupported { op, ty: vt, what };
        let (lo_vt, hi_vt) = self.halves(vt).ok_or_else(|| unsupported("split result of a type with no half"))?;
        let flags = self.dag.node(value).flags;
        let (lo, hi) = match op {
            ISD::Undef | ISD::Poison => (self.dag.get_undef(lo_vt), self.dag.get_undef(hi_vt)),
            // `SplitVecRes_BUILD_VECTOR`: the first lanes, then the rest.
            ISD::BuildVector => {
                let ops = self.dag.node(value).ops.clone();
                let lanes = lo_vt.lanes() as usize;
                (self.dag.get_build_vector(lo_vt, &ops[..lanes]), self.dag.get_build_vector(hi_vt, &ops[lanes..]))
            }
            // `SplitVecRes_INSERT_VECTOR_ELT`: into the half a constant index
            // lands in; a variable one is written over a stack copy, which is
            // loaded back in halves.
            ISD::InsertVectorElt => {
                let (vector, element, index) =
                    (self.dag.operand(value, 0), self.dag.operand(value, 1), self.dag.operand(value, 2));
                if let Some(at) = self.dag.constant(index) {
                    let (lo, hi) = self.split_vector(vector);
                    let lanes = u128::from(lo_vt.lanes());
                    if at < lanes {
                        (self.dag.get_node(ISD::InsertVectorElt, lo_vt, &[lo, element, index]), hi)
                    } else {
                        let index = self.dag.get_constant(at - lanes, self.dag.value_type(index));
                        (lo, self.dag.get_node(ISD::InsertVectorElt, hi_vt, &[hi, element, index]))
                    }
                } else {
                    let no_address = || unsupported("split insert into lanes with no address");
                    let (put, slot, whole) = self.dag.insert_through_stack(value).ok_or_else(no_address)?;
                    let loaded = self.dag.get_load(whole.mem_vt, put, slot, whole);
                    let EVT::Simple(lane) = whole.mem_vt.element() else { return Err(no_address()) };
                    let half = |vt: EVT| EVT::vector(lane, vt.lanes());
                    let (lo, hi) = self.split_load(loaded, half(lo_vt), half(hi_vt)).ok_or_else(no_address)?;
                    if whole.mem_vt.element() == lo_vt.element() {
                        (lo, hi)
                    } else {
                        (self.dag.get_node(ISD::Truncate, lo_vt, &[lo]), self.dag.get_node(ISD::Truncate, hi_vt, &[hi]))
                    }
                }
            }
            ISD::Load => {
                self.split_load(value, lo_vt, hi_vt).ok_or_else(|| unsupported("split load of lanes under a byte"))?
            }
            // `SplitVecRes_BinOp`, `SplitVecRes_TernaryOp`: each operand's
            // halves.
            op if is_elementwise(op) => {
                let ops = self.dag.node(value).ops.clone();
                let (mut los, mut his) = (Vec::new(), Vec::new());
                for operand in ops {
                    if self.dag.value_type(operand) != vt {
                        return Err(unsupported("split operation with an operand of another type"));
                    }
                    let (lo, hi) = self.split_vector(operand);
                    los.push(lo);
                    his.push(hi);
                }
                (self.dag.get_node_flags(op, lo_vt, &los, flags), self.dag.get_node_flags(op, hi_vt, &his, flags))
            }
            // `SplitVecRes_UnaryOp`: the result type may differ from the
            // operand's, and the operand splits too.
            op if is_conversion(op) => {
                let ops = self.dag.node(value).ops.clone();
                let (lo, hi) = if self.action(self.dag.value_type(ops[0])) == TypeAction::SplitVector {
                    self.split_vector(ops[0])
                } else {
                    self.split_vector_of(ops[0]).ok_or_else(|| unsupported("split conversion of a lone lane"))?
                };
                let (mut los, mut his) = (vec![lo], vec![hi]);
                los.extend_from_slice(&ops[1..]);
                his.extend_from_slice(&ops[1..]);
                (self.dag.get_node_flags(op, lo_vt, &los, flags), self.dag.get_node_flags(op, hi_vt, &his, flags))
            }
            ISD::SetCC => self.split_setcc(value).ok_or_else(|| unsupported("split compare"))?,
            ISD::VSelect => self.split_vselect(value, lo_vt, hi_vt).ok_or_else(|| unsupported("split select"))?,
            // `SplitRes_Select`, one condition for the whole vector: it picks
            // each half.
            ISD::Select => {
                let (condition, then, other) =
                    (self.dag.operand(value, 0), self.dag.operand(value, 1), self.dag.operand(value, 2));
                let (then_lo, then_hi) = self.split_vector(then);
                let (other_lo, other_hi) = self.split_vector(other);
                (
                    self.dag.get_node(ISD::Select, lo_vt, &[condition, then_lo, other_lo]),
                    self.dag.get_node(ISD::Select, hi_vt, &[condition, then_hi, other_hi]),
                )
            }
            // `SplitVecRes_CONCAT_VECTORS`: the first operands, then the rest.
            ISD::ConcatVectors => {
                let ops = self.dag.node(value).ops.clone();
                if ops.len() % 2 != 0 {
                    return Err(unsupported("split concatenation of an odd count of vectors"));
                }
                let half = ops.len() / 2;
                if half == 1 {
                    (ops[0], ops[1])
                } else {
                    (
                        self.dag.get_node(ISD::ConcatVectors, lo_vt, &ops[..half]),
                        self.dag.get_node(ISD::ConcatVectors, hi_vt, &ops[half..]),
                    )
                }
            }
            // `SplitVecRes_EXTRACT_SUBVECTOR`: each half of the piece, from the
            // same vector.
            ISD::ExtractSubvector => {
                let (vector, index) = (self.dag.operand(value, 0), self.dag.operand(value, 1));
                let at = self.dag.constant(index).ok_or_else(|| unsupported("split extract at a variable index"))?;
                let high = self.dag.get_constant(at + u128::from(lo_vt.lanes()), self.dag.value_type(index));
                (
                    self.dag.get_node(ISD::ExtractSubvector, lo_vt, &[vector, index]),
                    self.dag.get_node(ISD::ExtractSubvector, hi_vt, &[vector, high]),
                )
            }
            // `SplitVecRes_ExtendOp`.
            op if is_extend(op) => {
                self.split_extend(value, lo_vt, hi_vt).ok_or_else(|| unsupported("split extension"))?
            }
            // `SplitVecRes_VECTOR_SHUFFLE`: each result half is shuffles of two
            // of the four halves of the inputs, as many as its lanes need
            // (`processShuffleMasks`).
            //
            // DEVIATE VL2 arm64 2026-12-31 (closes when ours is at or under the
            // pin at Os bytes and O3 instrs: class row CLASS-VLEG): the pin's
            // `TryPeekThroughShufflesInputs`, the use of an input shuffle's or
            // `CONCAT_VECTORS`'s own operands, is not translated.
            ISD::VectorShuffle => self.split_shuffle(value, lo_vt),
            // `SplitVecRes_BITCAST`, an input that splits as well: the halves
            // are cast.
            ISD::BitCast if self.action(self.dag.value_type(self.dag.operand(value, 0))) == TypeAction::SplitVector => {
                let (lo, hi) = self.split_vector(self.dag.operand(value, 0));
                (self.dag.get_node(ISD::BitCast, lo_vt, &[lo]), self.dag.get_node(ISD::BitCast, hi_vt, &[hi]))
            }
            // `SplitVecRes_BITCAST` of an integer (or of the one lane that
            // stands for it): its halves, cast.
            ISD::BitCast => {
                let input = self.dag.operand(value, 0);
                let input_vt = self.dag.value_type(input);
                let integer = if input_vt.is_vector() && self.action(input_vt) == TypeAction::ScalarizeVector {
                    self.scalar(input)
                } else {
                    input
                };
                let from = self.dag.value_type(integer);
                if from.is_vector() || !from.is_integer() {
                    return Err(unsupported("split bitcast"));
                }
                let (low, high) = self.integer_halves(integer);
                let (low, high) = if self.dag.config().big_endian { (high, low) } else { (low, high) };
                (self.dag.get_node(ISD::BitCast, lo_vt, &[low]), self.dag.get_node(ISD::BitCast, hi_vt, &[high]))
            }
            // `SplitVecRes_SCALAR_TO_VECTOR`: the scalar is in the low half.
            ISD::ScalarToVector => {
                let scalar = self.dag.operand(value, 0);
                (self.dag.get_node(ISD::ScalarToVector, lo_vt, &[scalar]), self.dag.get_undef(hi_vt))
            }
            _ => return Err(unsupported("split result")),
        };
        self.set_split_vector(value, lo, hi);
        Ok(())
    }

    /// `SplitInteger`: the low and the high half of an integer.
    fn integer_halves(
        &mut self,
        value: SDValue,
    ) -> (SDValue, SDValue) {
        let whole = self.dag.value_type(value);
        let half = EVT::integer(whole.size_in_bits() / 2);
        let low = self.dag.get_node(ISD::Truncate, half, &[value]);
        let amount = self.shift_const(u128::from(half.size_in_bits()), whole);
        let shifted = self.dag.get_node(ISD::Srl, whole, &[value, amount]);
        (low, self.dag.get_node(ISD::Truncate, half, &[shifted]))
    }

    /// `SplitVecRes_VECTOR_SHUFFLE` less `TryPeekThroughShufflesInputs`.
    fn split_shuffle(
        &mut self,
        value: SDValue,
        half_vt: EVT,
    ) -> (SDValue, SDValue) {
        let (n0, n1) = (self.dag.operand(value, 0), self.dag.operand(value, 1));
        let (a_lo, a_hi) = self.split_vector(n0);
        let (b_lo, b_hi) = self.split_vector(n1);
        let mut inputs = [a_lo, a_hi, b_lo, b_hi];
        let new_elts = half_vt.lanes() as usize;
        let mut orig_mask = self.dag.shuffle_mask(value).to_vec();
        self.make_unique_inputs(&mut inputs, &mut orig_mask, new_elts);
        let orig_inputs = inputs;
        let mut halves = Vec::new();
        for half in 0..2 {
            // The output's lanes are read from up to four inputs.
            let mut mask = vec![-1; new_elts * inputs.len()];
            mask[..new_elts].copy_from_slice(&orig_mask[half * new_elts..(half + 1) * new_elts]);
            self.make_unique_inputs(&mut inputs, &mut mask, new_elts);
            let from_start = inputs;
            // The shuffle that first reads a register starts from the inputs
            // as they were; the one that reads its result again, from it.
            let (mut used, mut second_iteration) = (None, false);
            let mut output = None;
            for (_, step) in process_shuffle_masks(&mask, inputs.len(), inputs.len(), 1) {
                let node = match step {
                    ShuffleStep::NoInput => self.dag.get_poison(half_vt),
                    ShuffleStep::Single { mask, src } => {
                        let node = self.shuffle_or_build(half_vt, inputs[src], inputs[src], &mask);
                        inputs[src] = node;
                        node
                    }
                    ShuffleStep::Many { mask, first, second, .. } => {
                        if used.is_none() {
                            used = Some(first);
                        } else if used == Some(first) {
                            second_iteration = true;
                        }
                        let read = if second_iteration { inputs } else { from_start };
                        let node = self.shuffle_or_build(half_vt, read[first], read[second], &mask);
                        inputs[first] = node;
                        node
                    }
                };
                output = Some(node);
            }
            halves.push(output.expect("a destination register has a step"));
            inputs = orig_inputs;
        }
        (halves[0], halves[1])
    }

    /// The `BuildVector` lambda or `getVectorShuffle` of
    /// `SplitVecRes_VECTOR_SHUFFLE`: of two `BUILD_VECTOR`s, a `BUILD_VECTOR`
    /// of their lanes; else a shuffle (of one input, with `first == second`).
    fn shuffle_or_build(
        &mut self,
        vt: EVT,
        first: SDValue,
        second: SDValue,
        mask: &[i32],
    ) -> SDValue {
        let is_build = |this: &Self, node| this.dag.opcode(node) == ISD::BuildVector;
        if !(is_build(self, first) && is_build(self, second)) {
            let other = if first == second { self.dag.get_poison(vt) } else { second };
            return self.dag.get_vector_shuffle(vt, first, other, mask);
        }
        let (element, lanes) = (vt.element(), vt.lanes() as i32);
        let ops: Vec<SDValue> = mask
            .iter()
            .map(|&lane| {
                if lane < 0 {
                    return self.dag.get_poison(element);
                }
                let op = if lane >= lanes {
                    self.dag.operand(second, (lane - lanes) as usize)
                } else {
                    self.dag.operand(first, lane as usize)
                };
                if self.dag.value_type(op).size_in_bits() > element.size_in_bits() {
                    self.dag.get_node(ISD::Truncate, element, &[op])
                } else {
                    op
                }
            })
            .collect();
        self.dag.get_build_vector(vt, &ops)
    }

    /// `MakeUniqueInputs` of `SplitVecRes_VECTOR_SHUFFLE`: equal inputs are
    /// one (the constant ones first), an undefined one is none, and the mask
    /// follows.
    fn make_unique_inputs(
        &self,
        inputs: &mut [SDValue; 4],
        mask: &mut [i32],
        new_elts: usize,
    ) {
        let is_constant = |node: SDValue| {
            self.dag.opcode(node) == ISD::BuildVector
                && (0..self.dag.node(node).ops.len()).all(|at| {
                    matches!(
                        self.dag.opcode(self.dag.operand(node, at)),
                        ISD::Constant | ISD::Undef | ISD::Poison
                    )
                })
        };
        let (mut constants, mut others): (Vec<SDValue>, Vec<SDValue>) = (Vec::new(), Vec::new());
        for &input in inputs.iter() {
            let list = if is_constant(input) {
                &mut constants
            } else if !self.dag.is_undef(input) {
                &mut others
            } else {
                continue;
            };
            if !list.contains(&input) {
                list.push(input);
            }
        }
        if others.len() == inputs.len() {
            return;
        }
        for lane in mask.iter_mut().filter(|lane| **lane >= 0) {
            let source = inputs[*lane as usize / new_elts];
            let place = if self.dag.is_undef(source) {
                *lane = -1;
                continue;
            } else if let Some(at) = constants.iter().position(|&seen| seen == source) {
                at
            } else {
                constants.len() + others.iter().position(|&seen| seen == source).expect("a non-constant input")
            };
            *lane = (*lane as usize % new_elts + new_elts * place) as i32;
        }
        for (slot, &input) in constants.iter().chain(&others).enumerate() {
            inputs[slot] = input;
        }
    }

    /// `SplitVecRes_LOAD`: the first half at the address, the second one half
    /// on; their chains joined. `None` for an extending load.
    fn split_load(
        &mut self,
        load: SDValue,
        lo_vt: EVT,
        hi_vt: EVT,
    ) -> Option<(SDValue, SDValue)> {
        let (chain, ptr) = (self.dag.operand(load, 0), self.dag.operand(load, 1));
        let NodeData::Mem(info) = self.dag.node(load).data else { unreachable!("a load has a memory operand") };
        // an extending load halves the memory type with the result
        let (lo_mem, hi_mem) = match (info.ext, info.mem_vt.element()) {
            (Some(_), EVT::Simple(lane)) => (EVT::vector(lane, lo_vt.lanes()), EVT::vector(lane, hi_vt.lanes())),
            _ => (lo_vt, hi_vt),
        };
        if lo_mem.size_in_bits() % 8 != 0 {
            return None;
        }
        let step = u128::from(lo_mem.size_in_bits() / 8);
        let high_ptr = self.address_plus(ptr, step);
        let lo_info = MemInfo { mem_vt: lo_mem, ..info };
        let hi_info = MemInfo { mem_vt: hi_mem, align: info.align.min(step as u32), ..info };
        let (lo, hi) =
            (self.dag.get_load(lo_vt, chain, ptr, lo_info), self.dag.get_load(hi_vt, chain, high_ptr, hi_info));
        let chains = self.dag.get_token_factor(&[SDValue { node: lo.node, res: 1 }, SDValue { node: hi.node, res: 1 }]);
        self.replace_value_with(SDValue { node: load.node, res: 1 }, chains);
        Some((lo, hi))
    }

    /// The truncation whose result lane is under half its operand's: the pin
    /// does it in two steps (`SplitVecOp_TruncateHelper`).
    fn truncates_by_more_than_half(
        &self,
        node: SDValue,
        operand: SDValue,
    ) -> bool {
        let (result, source) = (self.dag.value_type(node), self.dag.value_type(operand));
        result.is_vector()
            && source.is_vector()
            && result.element().size_in_bits() * 2 < source.element().size_in_bits()
    }

    /// `SplitVectorOperand`: an operand `at` of node `n` is a vector to split.
    /// True if `n` was updated in place and must be looked at again.
    pub(super) fn split_vector_operand(
        &mut self,
        n: u32,
        at: usize,
    ) -> Result<bool, LegalizeError> {
        let node = SDValue { node: n, res: 0 };
        let op = self.dag.opcode(node);
        let operand = self.dag.operand(node, at);
        let unsupported = |what| LegalizeError::Unsupported { op, ty: self.dag.value_type(operand), what };
        let result = match op {
            // `SplitVecOp_STORE`, a plain store: the first half, then the
            // second one half on.
            ISD::Store if at == 1 => {
                let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 2));
                let NodeData::Mem(info) = self.dag.node(node).data else {
                    unreachable!("a store has a memory operand")
                };
                if info.mem_vt != self.dag.value_type(operand) {
                    return Err(unsupported("split truncating store"));
                }
                let (lo, hi) = self.split_vector(operand);
                let (lo_vt, hi_vt) = (self.dag.value_type(lo), self.dag.value_type(hi));
                let step = u128::from(lo_vt.size_in_bits() / 8);
                let high_ptr = self.address_plus(ptr, step);
                let lo_info = MemInfo { mem_vt: lo_vt, ..info };
                let hi_info = MemInfo { mem_vt: hi_vt, align: info.align.min(step as u32), ..info };
                let low_store = self.dag.get_store(chain, lo, ptr, lo_info);
                let high_store = self.dag.get_store(chain, hi, high_ptr, hi_info);
                self.dag.get_token_factor(&[low_store, high_store])
            }
            // `SplitVecOp_UnaryOp`: the result is legal, the operand splits:
            // each half converted to half the result, then joined.
            // `SplitVecOp_TruncateHelper`: a truncation to less than half the
            // lane is two: each half to half the lane (a legal result
            // type), joined, then the rest.
            ISD::Truncate if at == 0 && self.truncates_by_more_than_half(node, operand) => {
                let result_vt = self.dag.value_type(node);
                let (lo, hi) = self.split_vector(operand);
                let lanes = self.dag.value_type(lo).lanes();
                let half_bits = self.dag.value_type(operand).element().size_in_bits() / 2;
                let half = MVT::integer(half_bits)
                    .and_then(|element| MVT::vector(element, lanes))
                    .map(EVT::Simple)
                    .ok_or_else(|| unsupported("split truncation with no half-lane type"))?;
                let inter = MVT::integer(half_bits)
                    .and_then(|element| MVT::vector(element, lanes * 2))
                    .map(EVT::Simple)
                    .ok_or_else(|| unsupported("split truncation with no half-lane type"))?;
                let (lo, hi) =
                    (self.dag.get_node(ISD::Truncate, half, &[lo]), self.dag.get_node(ISD::Truncate, half, &[hi]));
                let joined = self.dag.get_node(ISD::ConcatVectors, inter, &[lo, hi]);
                self.dag.get_node(ISD::Truncate, result_vt, &[joined])
            }
            op if at == 0 && is_conversion(op) => {
                let result_vt = self.dag.value_type(node);
                let (lo, hi) = self.split_vector(operand);
                let lanes = self.dag.value_type(lo).lanes();
                let EVT::Simple(element) = result_vt.element() else {
                    return Err(unsupported("convert to a non-simple lane"));
                };
                let out = MVT::vector(element, lanes)
                    .map(EVT::Simple)
                    .ok_or_else(|| unsupported("split conversion with no half result type"))?;
                let flags = self.dag.node(node).flags;
                let mut lo_ops = vec![lo];
                let mut hi_ops = vec![hi];
                let rest = self.dag.node(node).ops[1..].to_vec();
                lo_ops.extend_from_slice(&rest);
                hi_ops.extend_from_slice(&rest);
                let (lo, hi) = (
                    self.dag.get_node_flags(op, out, &lo_ops, flags),
                    self.dag.get_node_flags(op, out, &hi_ops, flags),
                );
                self.dag.get_node(ISD::ConcatVectors, result_vt, &[lo, hi])
            }
            // `SplitVecOp_VECREDUCE`: the halves combined by the scalar
            // operation, then reduced.
            op if op.vec_reduce_base_opcode().is_some() => {
                let base = op.vec_reduce_base_opcode().expect("a reduction");
                let (lo, hi) = self.split_vector(operand);
                let half = self.dag.value_type(lo);
                let flags = self.dag.node(node).flags;
                let partial = self.dag.get_node_flags(base, half, &[lo, hi], flags);
                self.dag.get_node_flags(op, self.dag.value_type(node), &[partial], flags)
            }
            // `SplitVecOp_EXTRACT_VECTOR_ELT`, a variable index: the vector
            // is stored, and the store splits in its turn.
            ISD::ExtractElement if at == 0 && self.dag.constant(self.dag.operand(node, 1)).is_none() => {
                let ty = self.dag.value_type(operand);
                // The lanes are made byte-addressable first: any-extended to
                // bytes, one byte read and truncated (the pin does the same).
                if ty.element().size_in_bits() % 8 != 0 {
                    let wide = EVT::Vector(MVT::I8, ty.lanes());
                    let bytes = self.dag.get_node(ISD::AnyExtend, wide, &[operand]);
                    let byte = self.dag.get_node(ISD::ExtractElement, EVT::I8, &[bytes, self.dag.operand(node, 1)]);
                    let result_vt = self.dag.value_type(node);
                    return {
                        let result = self.dag.get_node(ISD::Truncate, result_vt, &[byte]);
                        self.replace_value_with(node, result);
                        Ok(false)
                    };
                }
                let what = "split extract of lanes with no address";
                self.dag.extract_through_stack(node).ok_or(LegalizeError::Unsupported { op, ty, what })?
            }
            // A constant index.
            ISD::ExtractElement if at == 0 => {
                let index = self.dag.operand(node, 1);
                let lane = self.dag.constant(index).expect("a constant index");
                let (lo, hi) = self.split_vector(operand);
                let lanes = u128::from(self.dag.value_type(lo).lanes());
                let vt = self.dag.value_type(node);
                if lane < lanes {
                    self.dag.get_node(ISD::ExtractElement, vt, &[lo, index])
                } else {
                    let index = self.dag.get_constant(lane - lanes, self.dag.value_type(index));
                    self.dag.get_node(ISD::ExtractElement, vt, &[hi, index])
                }
            }
            // `SplitVecOp_EXTRACT_SUBVECTOR`: the piece is in the low half, or
            // it is a whole piece of the high half.
            ISD::ExtractSubvector if at == 0 => {
                let index = self.dag.operand(node, 1);
                let at_lane =
                    self.dag.constant(index).ok_or_else(|| unsupported("split extract at a variable index"))?;
                let (lo, hi) = self.split_vector(operand);
                let result_vt = self.dag.value_type(node);
                let (lo_lanes, lanes) = (u128::from(self.dag.value_type(lo).lanes()), u128::from(result_vt.lanes()));
                if at_lane + lanes <= lo_lanes {
                    self.dag.get_node(ISD::ExtractSubvector, result_vt, &[lo, index])
                } else if at_lane >= lo_lanes && (at_lane - lo_lanes) % lanes == 0 {
                    let index = self.dag.get_constant(at_lane - lo_lanes, self.dag.value_type(index));
                    self.dag.get_node(ISD::ExtractSubvector, result_vt, &[hi, index])
                } else {
                    return Err(unsupported("split extract across the halves"));
                }
            }
            // `SplitVecOp_BITCAST` to an integer: the halves' integers, joined.
            ISD::BitCast if !self.dag.value_type(node).is_vector() && self.dag.value_type(node).is_integer() => {
                let whole = self.dag.value_type(node);
                let (lo, hi) = self.split_vector(operand);
                let (lo, hi) = if self.dag.config().big_endian { (hi, lo) } else { (lo, hi) };
                let half = EVT::integer(whole.size_in_bits() / 2);
                let lo = self.dag.get_node(ISD::BitCast, half, &[lo]);
                let hi = self.dag.get_node(ISD::BitCast, half, &[hi]);
                let lo = self.dag.get_node(ISD::ZeroExtend, whole, &[lo]);
                let hi = self.dag.get_node(ISD::ZeroExtend, whole, &[hi]);
                let amount = self.shift_const(u128::from(half.size_in_bits()), whole);
                let hi = self.dag.get_node(ISD::Shl, whole, &[hi, amount]);
                self.dag.get_node(ISD::Or, whole, &[lo, hi])
            }
            _ => return Err(unsupported("split operand")),
        };
        if result.node == n {
            return Ok(true);
        }
        self.replace_value_with(node, result);
        Ok(false)
    }
}
