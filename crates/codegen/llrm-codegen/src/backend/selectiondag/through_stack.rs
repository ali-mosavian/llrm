//! A vector's lane reached through a stack slot, as the pin's
//! `ExpandExtractFromVectorThroughStack`, `ExpandINSERT_VECTOR_ELT` and the
//! variable index of `SplitVecOp_EXTRACT_VECTOR_ELT` and
//! `SplitVecRes_INSERT_VECTOR_ELT`: one expansion for both legalizers, the type
//! legalizer for a vector it splits and the operation legalizer for a lane the
//! target cannot reach.

use llrm_sdag::isd::ISD;
use llrm_sdag::mvt::{EVT, MVT};

use super::dag::{MemBase, MemInfo, SDNodeFlags, SDValue, SelectionDAG};

impl SelectionDAG {
    /// `ExpandExtractFromVectorThroughStack`: the vector is spilled and the
    /// lane is loaded from the stack slot, at the clamped, scaled index
    /// (`getVectorElementPointer`), any-extended where the result is wider than
    /// a lane (a promoted `i8`).
    pub(crate) fn extract_through_stack(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (vector, index) = (self.operand(node, 0), self.operand(node, 1));
        let vt = self.value_type(vector);
        let lane = vt.element();
        let lane_bytes = lane.size_in_bits() / 8;
        let count = vt.lanes();
        if lane_bytes == 0 || !count.is_power_of_two() || self.config().big_endian {
            return None;
        }
        let result = self.value_type(node);
        let cell = self.create_stack_temporary(vt.size_in_bits() / 8, 16);
        let pointer = self.config().pointer;
        let slot = self.get_frame_index(pointer, cell);
        let whole = MemInfo {
            mem_vt: vt,
            align: 16,
            volatile: false,
            base: MemBase::Stack(cell),
            ext: None,
            space: 0,
            ordering: None,
        };
        let entry = self.entry_node();
        let spill = self.get_store(entry, vector, slot, whole);
        let from = match self.constant(index) {
            Some(at) => {
                let at = u32::try_from(at).ok()? % count;
                self.get_object_ptr_offset(slot, i64::from(at * lane_bytes))
            }
            None => self.vector_element_pointer(slot, index, count, lane_bytes),
        };
        let part = MemInfo { mem_vt: lane, align: lane_bytes.min(16), ..whole };
        Some(if result == lane {
            self.get_load(lane, spill, from, part)
        } else {
            self.get_ext_load(super::actions::LoadExt::ExtLoad, result, spill, from, part)
        })
    }

    /// The vector spilled and the element stored over its lane: the chain
    /// after both, the slot and what it holds. Lanes under a byte are
    /// any-extended to bytes first, so the slot's type may be wider than the
    /// node's and the caller truncates what it loads.
    pub(crate) fn insert_through_stack(
        &mut self,
        node: SDValue,
    ) -> Option<(SDValue, SDValue, MemInfo)> {
        let (mut vector, element, index) = (self.operand(node, 0), self.operand(node, 1), self.operand(node, 2));
        let mut vt = self.value_type(node);
        let count = vt.lanes();
        if !count.is_power_of_two() || self.config().big_endian {
            return None;
        }
        let mut lane = vt.element();
        if !lane.size_in_bits().is_multiple_of(8) {
            let byte = MVT::integer(lane.size_in_bits().next_power_of_two().max(8))?;
            lane = EVT::Simple(byte);
            vt = EVT::vector(byte, count);
            vector = self.get_node(ISD::AnyExtend, vt, &[vector]);
        }
        let lane_bytes = lane.size_in_bits() / 8;
        let cell = self.create_stack_temporary(vt.size_in_bits() / 8, 16);
        let pointer = self.config().pointer;
        let slot = self.get_frame_index(pointer, cell);
        let whole = MemInfo {
            mem_vt: vt,
            align: 16,
            volatile: false,
            base: MemBase::Stack(cell),
            ext: None,
            space: 0,
            ordering: None,
        };
        let entry = self.entry_node();
        let spill = self.get_store(entry, vector, slot, whole);
        let value = if self.value_type(element) == lane { element } else { self.get_sext_or_trunc(element, lane) };
        let to = match self.constant(index) {
            Some(at) => {
                let at = u32::try_from(at).ok()? % count;
                self.get_object_ptr_offset(slot, i64::from(at * lane_bytes))
            }
            None => self.vector_element_pointer(slot, index, count, lane_bytes),
        };
        let put = self.get_store(spill, value, to, MemInfo { mem_vt: lane, align: lane_bytes.min(16), ..whole });
        Some((put, slot, whole))
    }

    /// `TargetLowering::getVectorElementPointer` of a variable index: the index
    /// clamped into the vector (`clampDynamicVectorIndex`, an `and` for a
    /// power-of-two lane count), scaled by the lane size and added to the
    /// vector's address.
    pub(crate) fn vector_element_pointer(
        &mut self,
        vector: SDValue,
        index: SDValue,
        lanes: u32,
        lane_bytes: u32,
    ) -> SDValue {
        let index_vt = self.value_type(index);
        debug_assert!(lanes.is_power_of_two());
        let mask = self.get_constant(u128::from(lanes - 1), index_vt);
        let clamped = self.get_node(ISD::And, index_vt, &[index, mask]);
        let size = self.get_constant(u128::from(lane_bytes), index_vt);
        let scaled = self.get_node(ISD::Mul, index_vt, &[clamped, size]);
        self.get_mem_base_plus_offset(vector, scaled, SDNodeFlags::default())
    }
}
