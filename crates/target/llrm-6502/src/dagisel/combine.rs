//! Target DAG combines: a multiply by a constant of the form `2^N +- 1` (times
//! a power of two) is a shift and an add or subtract, not a call to the
//! multiply routine.
//!
//! DEVIATE: the pin does this in `visitMUL` when `TLI.decomposeMulByConstant`
//! says so
//! ([L4908](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L4908));
//! the shared combiner has no such hook, so it is a target combine on `Mul`
//! that runs when the generic `visitMUL` finds nothing. Only the one-shift
//! forms of the pin's block: no `2^N +- 2^M`. Exit: the hook in the shared
//! `visit_mul`.

use llrm_codegen::backend::selectiondag::dag_combiner::{CombineHooks, CombineLevel};
use llrm_codegen::backend::selectiondag::isd::{CondCode, ISD};
use llrm_codegen::backend::selectiondag::known_bits::masked_value_is_zero;
use llrm_codegen::backend::selectiondag::mvt::EVT;
use llrm_codegen::backend::selectiondag::{LoadExt, NodeData, SDValue, SelectionDAG};

use super::lowering::{carry_byte, mosisd};

/// `sized`: the function is tuned for size (`optsize`, `minsize`).
/// `synthesize`: the module-level re-selection of `mulimage` is running, which
/// may expand a multiply by three signed digits.
pub struct MosCombines {
    pub sized: bool,
    pub synthesize: bool,
    /// The block is outside every loop and a multiply by a constant is priced
    /// as in a function tuned for size (`mulimage::call_when_it_pays`).
    pub call_multiply: bool,
    /// The function is tuned for size, also while `mulimage` re-selects it
    /// with `sized` cleared: a long shifted by 3 to 7 bits is a chain only
    /// where it is not (`long_shift_in_bytes`).
    pub tuned_for_size: bool,
    /// The level is -Os or -Oz: no long shift is a chain
    /// (`long_shift_in_bytes`).
    pub at_size_level: bool,
}

/// The combines after legalization: only the shared-shift answer, which every
/// run of the combiner must give alike (a fold the first run declined would
/// be made by the next).
pub struct MosLateCombines;

impl CombineHooks for MosLateCombines {
    /// `isTruncateFree` and `isZExtFree` for a word and its low byte: the
    /// byte is a lane of the pair, and an any-extension leaves the high one
    /// unwritten. `ShrinkDemandedOp` then does an add or a subtract whose
    /// result is truncated (`p - s` returned as a byte) on the byte, not on the
    /// word with its high half dropped after (`schr` -O2 47 B).
    fn free_narrowing(
        &self,
        wide: EVT,
        narrow: EVT,
    ) -> bool {
        wide == EVT::I16 && narrow == EVT::I8
    }

    /// DEVIATE 6502-SHIFTPAIR-MASK (owner llrm-target-6502, exit 2027-03-13,
    /// measured 2026-12-24 in deviation-card-6502-2026-12-24):
    /// the pin folds `(srl (shl x, c1), c2)` to a mask. Our isel has no cheap
    /// `and (shl x, n)` for the 32-bit constant shift: a 4-iteration
    /// `rol`/`dex`/`bne` loop where the pair stays an outlined `lsr` chain
    /// (long_shift_by_bits -O2 +9 B, +186 clk). Exit: the isel shape.
    fn should_fold_constant_shift_pair_to_mask(
        &self,
        _dag: &SelectionDAG,
        _shift: SDValue,
    ) -> bool {
        false
    }

    /// DEVIATE 6502-PAIR-SHIFT: see [`keeps_pair_shift_whole`].
    fn wants_shift_of_shifted_logic(
        &self,
        dag: &SelectionDAG,
        shift: SDValue,
    ) -> bool {
        !keeps_pair_shift_whole(dag, shift)
    }

    /// DEVIATE SD257: a word `or` of two bytes read as a long is a byte `or`
    /// (`logical_value` 410 -> 402 B).
    fn known_zero_narrowing(&self) -> bool {
        true
    }

    /// DEVIATE 6502-SHL-COMMUTE: as [`MosCombines`]; every run of the
    /// combiner must give alike.
    fn is_desirable_to_commute_with_shift(
        &self,
        _dag: &SelectionDAG,
        _shift: SDValue,
        _level: CombineLevel,
    ) -> bool {
        false
    }

    fn fold_shift_of_shared_shift(
        &self,
        vt: EVT,
        inner: u32,
    ) -> bool {
        folds_shared_shift(vt, inner)
    }

    /// The pieces of a wide shift by one are made by type legalization, after
    /// the first run: [`funnel_by_one`] reads them here.
    fn has_target_combine(
        &self,
        op: ISD,
    ) -> bool {
        matches!(op, ISD::Or | ISD::Add | ISD::UAddOCarry)
    }

    fn perform_dag_combine(
        &mut self,
        dag: &mut SelectionDAG,
        node: SDValue,
        _level: CombineLevel,
    ) -> Option<SDValue> {
        match dag.opcode(node) {
            ISD::UAddOCarry => borrow_as_carry(dag, node).or_else(|| load_to_the_right(dag, node)),
            _ => funnel_by_one(dag, node),
        }
    }
}

/// A word shift by a constant of two bytes joined into the word (`lo | hi <<
/// 8`, the form a `BuildPair` of an A:X argument or result takes): the pin's
/// `combineShiftOfShiftedLogic` splits it into a shift of each byte and an
/// `or` (`x << 1` of an argument: 22 B against 8), where the word shift is one
/// chain of `asl; rol` through A.
///
/// DEVIATE 6502-PAIR-SHIFT (owner 6502, exit 2027-03-13, measured 2026-12-24 in
/// deviation-card-6502-2026-12-24): the pin legalizes the word into byte lanes
/// before this fold sees it. Measured 2026-12-01 by pinning the fold (llc
/// 0d2de4a353): no change on the 81 corpus programs at any level;
/// `word_shift.rs` goes from 8 B to 17 B for `x << 1` and 11 B to 21 B for `x
/// << 2` at -O2 (judge clocks + 3 B, both worse). Exit: the pin's fold passes
/// `word_shift.rs` and the `lz4` tests, or the corpus holds a program the two
/// differ on.
fn keeps_pair_shift_whole(
    dag: &SelectionDAG,
    shift: SDValue,
) -> bool {
    let logic = dag.operand(shift, 0);
    if dag.value_type(shift) != EVT::I16 || dag.opcode(logic) != ISD::Or {
        return false;
    }
    // exactly the legalizer's `BuildPair`: `zext lo | (anyext hi << 8)`, both
    // pieces bytes
    let byte_extended = |value: SDValue, ops: &[ISD]| {
        ops.contains(&dag.opcode(value)) && dag.value_type(dag.operand(value, 0)) == EVT::I8
    };
    let high = |value: SDValue| {
        dag.opcode(value) == ISD::Shl
            && dag.constant(dag.operand(value, 1)) == Some(8)
            && byte_extended(dag.operand(value, 0), &[ISD::AnyExtend, ISD::ZeroExtend])
    };
    let (a, b) = (dag.operand(logic, 0), dag.operand(logic, 1));
    (byte_extended(a, &[ISD::ZeroExtend]) && high(b)) || (byte_extended(b, &[ISD::ZeroExtend]) && high(a))
}

/// A word shift by 1 to 4 is a chain of that many steps for both bytes, and
/// the other half reads it; from 5 a byte shift or a bit trick is cheaper
/// than the chain whoever else reads it.
fn folds_shared_shift(
    vt: EVT,
    inner: u32,
) -> bool {
    vt != EVT::I16 || inner >= 5
}

impl CombineHooks for MosCombines {
    /// DEVIATE AVG-SUM: `adc` leaves the carry of a word's sum to shift in.
    fn averages_by_bits(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        (op, vt) != (ISD::AvgFloorU, EVT::I16)
    }

    /// DEVIATE 6502-TRUNC-FREE (owner 6502, exit 2027-03-31): llvm-mos
    /// (`MOSTargetLowering::isTruncateFree`) calls every narrowing free.
    /// `(x & 1) == 0` is then the sign of an `i1`, for which the isel adds a
    /// `cmp #1` to `and #1`: 2026-12-30, `shift_int32_variable` -Os +2 B and
    /// +768 clk, -O2 +402 clk, no other cell over its ceiling. `expandAVG`,
    /// which asks `Hooks::is_truncate_free`, would also widen a signed byte's
    /// average: 22 instructions, not 11. Exit: the isel branches on the Z of
    /// `and #1`, and the widened average is no larger.
    fn is_truncate_free(
        &self,
        _from: EVT,
        _to: EVT,
    ) -> bool {
        false
    }

    /// `isTruncateFree` and `isZExtFree` for a word and its low byte: the
    /// byte is a lane of the pair, and an any-extension leaves the high one
    /// unwritten. `ShrinkDemandedOp` then does an add or a subtract whose
    /// result is truncated (`p - s` returned as a byte) on the byte, not on the
    /// word with its high half dropped after (`schr` -O2 47 B).
    fn free_narrowing(
        &self,
        wide: EVT,
        narrow: EVT,
    ) -> bool {
        wide == EVT::I16 && narrow == EVT::I8
    }

    /// DEVIATE 6502-SHIFTPAIR-MASK (owner llrm-target-6502, exit 2027-03-13):
    /// the pin folds `(srl (shl x, c1), c2)` to a mask. Our isel has no cheap
    /// `and (shl x, n)` for the 32-bit constant shift: a 4-iteration
    /// `rol`/`dex`/`bne` loop where the pair stays an outlined `lsr` chain
    /// (long_shift_by_bits -O2 +9 B, +186 clk). Exit: the isel shape.
    fn should_fold_constant_shift_pair_to_mask(
        &self,
        _dag: &SelectionDAG,
        _shift: SDValue,
    ) -> bool {
        false
    }

    /// DEVIATE 6502-PAIR-SHIFT: see [`keeps_pair_shift_whole`].
    fn wants_shift_of_shifted_logic(
        &self,
        dag: &SelectionDAG,
        shift: SDValue,
    ) -> bool {
        !keeps_pair_shift_whole(dag, shift)
    }

    /// DEVIATE SD257: a word `or` of two bytes read as a long is a byte `or`
    /// (`logical_value` 410 -> 402 B).
    fn known_zero_narrowing(&self) -> bool {
        true
    }

    /// DEVIATE 6502-SHL-COMMUTE (owner 6502, exit 2027-03-31): `(x + c) << n`
    /// stays. Commuted, the shift runs on the zero-page cells (`asl rc17;
    /// rol rc18`) where the add went through Y and X (bintree -O2 +20 B).
    /// The pin's default is true (@ d1106deb71). Measured 2026-12-28
    /// without it (170 programs): -Os +106 B (`mul_constants` +180,
    /// `signbit_idioms` -112), -O2 +483 B and +198,546 clk. Exit: the
    /// commuted form no larger net.
    fn is_desirable_to_commute_with_shift(
        &self,
        _dag: &SelectionDAG,
        _shift: SDValue,
        _level: CombineLevel,
    ) -> bool {
        false
    }

    fn has_target_combine(
        &self,
        op: ISD,
    ) -> bool {
        matches!(
            op,
            ISD::Mul | ISD::Add | ISD::Sub | ISD::Srl | ISD::Shl | ISD::Truncate | ISD::Or | ISD::SetCC
        )
    }

    /// DEVIATE 6502-SHARED-SHIFT: a word shift is one instruction whose two
    /// bytes both come from one chain, so the high half of `x >> 3` reads that
    /// shift, not a byte shift of its own (`x >> 11`). Exit: none; the pin's
    /// pieces are shared by node CSE.
    fn fold_shift_of_shared_shift(
        &self,
        vt: EVT,
        inner: u32,
    ) -> bool {
        folds_shared_shift(vt, inner)
    }

    fn perform_dag_combine(
        &mut self,
        dag: &mut SelectionDAG,
        node: SDValue,
        _level: CombineLevel,
    ) -> Option<SDValue> {
        match dag.opcode(node) {
            ISD::Add => borrow_of_ult(dag, node)
                .or_else(|| widened_add_with_carry(dag, node))
                .or_else(|| word_with_loaded_byte(dag, node))
                .or_else(|| funnel_by_one(dag, node))
                .or_else(|| low_bit_in_carry(dag, node)),
            ISD::Sub => borrow_of_ult(dag, node)
                .or_else(|| negated_high_byte_minus(dag, node))
                .or_else(|| word_with_loaded_byte(dag, node)),
            ISD::Srl => half_of_pair(dag, node)
                .or_else(|| long_shift_in_bytes(dag, node, self.tuned_for_size, self.at_size_level)),
            ISD::Truncate => half_of_pair(dag, node),
            ISD::Shl => shifted_byte_in_pieces(dag, node)
                .or_else(|| long_shift_in_bytes(dag, node, self.tuned_for_size, self.at_size_level)),
            ISD::Or => funnel_by_one(dag, node),
            ISD::SetCC => range_on_low_byte(dag, node),
            ISD::Mul => decompose_mul(dag, node, self.sized || self.call_multiply, self.synthesize),
            // the combiner offers every target node to the hook
            _ => None,
        }
    }
}

/// `uaddo_carry (load p), x, c` is `uaddo_carry x, (load p), c`: the load is
/// the operand the memory forms (`ADDOC8M`, `ADDOC16MX`, `ADDOC8P`...) take.
/// `uaddo_carry x, y, borrow` where the carry-in is the borrow of a subtract:
/// the shared combiner makes it of `x + zext(usubo(a, b).1)`, as the pin does.
/// The `Carry` operand is the hardware C, and `sbc` leaves C inverted, so the
/// `adc` read the borrow upside down (`sub_overflow` returned 3 for 4). The
/// borrow is read as a byte and made a carry again, as ARM's and AArch64's
/// lowering of `UADDO_CARRY` invert theirs.
fn borrow_as_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let borrow = dag.operand(node, 2);
    if borrow.res != 1 || !matches!(dag.opcode(borrow), ISD::USubO | ISD::USubOCarry) {
        return None;
    }
    let byte = carry_byte(dag, borrow);
    let bit = dag.get_node_multi(mosisd::SRL1C, &[EVT::I8, EVT::I1], &[byte]);
    let values = dag.node(node).values.clone();
    let (x, y) = (dag.operand(node, 0), dag.operand(node, 1));
    Some(dag.get_node_multi(ISD::UAddOCarry, &values, &[x, y, SDValue { node: bit.node, res: 1 }]))
}

/// The matcher commutes the two-operand `uaddo` but not the three-operand carry
/// form, so a sum whose total is the second operand kept a copy of every loaded
/// byte (`lda buf+2,x; sta rc7; ..; lda rc7; adc rc2`, ring's `total +=
/// buf[i]`).
///
/// Pass: LLVM `DAGCombiner::visitUADDO_CARRY`: "canonicalize constant to RHS".
/// Translation: the same swap, for a load (a constant stays last: the generic
/// fold would swap it back).
fn load_to_the_right(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (a, b, carry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let loaded = |dag: &SelectionDAG, v: SDValue| {
        v.res == 0 && dag.opcode(v) == ISD::Load && dag.has_one_use_of_value(v) && dag.value_type(v) != EVT::OTHER
    };
    // the generic combine puts a constant last: swapping it first would be
    // undone, to no end
    if !loaded(dag, a) || dag.opcode(b) == ISD::Load || dag.constant(b).is_some() {
        return None;
    }
    let values = dag.node(node).values.clone();
    Some(dag.get_node_multi(ISD::UAddOCarry, &values, &[b, a, carry]))
}

/// A global read by two users, one a memory-operand op, is read again by that
/// op: `adc state`, not a zero-page copy of every byte the other user also
/// reads (`state * 3`: `state << 1` and `+ state`). Each such user gets a load
/// of its own, ordered after the first on the chain.
///
/// Pass: llvm-mos `MOSInstructionSelector.cpp` `shouldFoldMemAccess`: an
/// absolute load folds into each of at most two users (`MaxNumUsers`; a
/// reference past the first costs 1 byte and 1 clock, the copy it saves 2
/// bytes and 3 clocks, plus the load). Translation: the shared matcher folds a
/// load of one use only (`SelectionDAGISel`), so the second read is made
/// here, as `getLoad` over the first one's chain; the matcher still checks the
/// fold is legal (a store between them keeps the register). The pass's
/// volatile and ordered-access refusals are the first test. Run once over the
/// legal DAG, not as a combine: the combiner's load CSE merges the second read
/// back into the first, and the two fight (`va_copy` made 131,073 nodes).
pub fn reload_into_memory_operands(dag: &mut SelectionDAG) {
    for node in dag.node_ids().collect::<Vec<_>>() {
        if dag.opcode(SDValue { node, res: 0 }) == ISD::Load && dag.has_users(SDValue { node, res: 0 }) {
            reload_one(dag, SDValue { node, res: 0 });
        }
    }
}

fn reload_one(
    dag: &mut SelectionDAG,
    load: SDValue,
) {
    let NodeData::Mem(info) = dag.node(load).data else { return };
    let vt = dag.value_type(load);
    if load.res != 0
        || info.volatile
        || info.ordering.is_some()
        || info.ext.is_some()
        || !matches!(vt, EVT::I8 | EVT::I16)
        || !is_global_address(dag, dag.operand(load, 1))
    {
        return;
    }
    let users: Vec<u32> = dag.users(load).collect();
    // a shift and the funnel shift by one that makes its high half read the
    // same load: the pin's shift of a byte is one user of it
    let reads = |op: ISD| users.iter().any(|&u| dag.opcode(SDValue { node: u, res: 0 }) == op);
    let counted = users.len() - usize::from(reads(ISD::Shl) && reads(mosisd::FSHL1));
    if counted != 2 {
        return;
    }
    // the operand the op's `.td` pattern takes a load in
    let takes = |dag: &SelectionDAG, user: u32| -> Option<usize> {
        let user = SDValue { node: user, res: 0 };
        let positions: Vec<usize> = (0..dag.node(user).ops.len()).filter(|&i| dag.operand(user, i) == load).collect();
        let [at] = positions[..] else { return None };
        let commutes =
            matches!(
                dag.opcode(user),
                ISD::Add | ISD::And | ISD::Or | ISD::Xor | ISD::UAddO | ISD::UAddOCarry
            );
        let second = matches!(
            dag.opcode(user),
            ISD::Sub | ISD::USubO | ISD::USubOCarry | mosisd::CMP
        );
        ((commutes && at < 2) || (second && at == 1)).then_some(at)
    };
    let mut takers: Vec<(u32, usize)> = users.iter().filter_map(|&u| takes(dag, u).map(|at| (u, at))).collect();
    // both counted users take one: the last keeps the first load
    if takers.len() == counted {
        takers.pop();
    }
    if takers.is_empty() {
        return;
    }
    let mut chain = SDValue { node: load.node, res: 1 };
    let ptr = dag.operand(load, 1);
    for (user, at) in takers {
        let again = dag.get_load(vt, chain, ptr, info);
        let mut ops = dag.node(SDValue { node: user, res: 0 }).ops.clone();
        ops[at] = again;
        // an equal node already reads the new load: it takes the user's place
        let same = dag.update_node_operands(user, &ops);
        if same != user {
            for res in 0..dag.node(SDValue { node: user, res: 0 }).values.len() as u8 {
                dag.replace_all_uses_with(SDValue { node: user, res }, SDValue { node: same, res });
            }
        }
        // what read the chain after the first read follows the second
        dag.replace_uses_except(chain, SDValue { node: again.node, res: 1 }, again.node);
        chain = SDValue { node: again.node, res: 1 };
    }
}

/// A global's address, with or without a constant offset: what `MOSAbs` takes.
fn is_global_address(
    dag: &SelectionDAG,
    address: SDValue,
) -> bool {
    let wrapper = match (dag.opcode(address) == ISD::Add).then(|| dag.constant(dag.operand(address, 1))) {
        Some(Some(c)) if c < 65536 => dag.operand(address, 0),
        _ => address,
    };
    dag.opcode(wrapper) == mosisd::WRAPPER && dag.opcode(dag.operand(wrapper, 0)) == ISD::TargetGlobalAddress
}

/// `(x - c) <u n` of a word, with `0 < c` and `c + n <= 256`: `x` lies in
/// `[c, c + n)`, below 256, so its high byte is zero and the low byte moves to
/// `lo - c`. The word is compared as `(lo(x) - c, hi(x)) <u n`: a byte subtract
/// where the word subtract made both bytes (`isspace`'s `c >= 9 && c <= 13`,
/// `adc #255` on the high byte and a borrow chain into the compare).
///
/// DEVIATE SD258 (owner llrm-target-6502, exit 2027-03-13, measured 2026-12-24
/// in deviation-card-6502-2026-12-24): the pin keeps the word range check
/// (`foldRangeTest`'s result) for the target to lower; a target with byte lanes
/// gains the narrower subtract. Not a pin combine. Measured 2026-12-06, off (an
/// env switch on one binary), `select_copy_compare_range`: +5 B and +511 clk at
/// every level; the 81 programs do not move.
fn range_on_low_byte(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (sum, bound) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.value_type(sum) != EVT::I16
        || dag.opcode(sum) != ISD::Add
        || !matches!(
            dag.node(dag.operand(node, 2)).data,
            NodeData::CondCode(CondCode::SetULt)
        )
    {
        return None;
    }
    let (x, offset) = (dag.operand(sum, 0), dag.constant(dag.operand(sum, 1))?);
    let (n, c) = (dag.constant(bound)?, (0x10000 - offset) & 0xFFFF);
    if c == 0 || c > 255 || n == 0 || c + n > 256 {
        return None;
    }
    let vt = dag.value_type(node);
    let low = dag.get_node(ISD::Truncate, EVT::I8, &[x]);
    let eight = dag.get_constant(8, EVT::I16);
    let shifted = dag.get_node(ISD::Srl, EVT::I16, &[x, eight]);
    let high = dag.get_node(ISD::Truncate, EVT::I8, &[shifted]);
    let c_byte = dag.get_constant(c, EVT::I8);
    let diff = dag.get_node(ISD::Sub, EVT::I8, &[low, c_byte]);
    let pair = dag.get_node(ISD::BuildPair, EVT::I16, &[diff, high]);
    Some(dag.get_setcc(vt, pair, bound, CondCode::SetULt))
}

/// `(a << 1) | (b >> 15)` and `(a << 15) | (b >> 1)` of a word: one bit crosses
/// from `b` (`a`) to the other word, `FSHL1` and `FSHR1`. A wide shift by one
/// bit is split into words that way (`ExpandShiftByConstant`); it was a bit
/// made into a byte (`asl a; lda #0; rol a`) and `ora`ed in.
///
/// The pin's analogue is `MatchRotate`'s funnel shift
/// ([DAGCombiner.cpp#L9464](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L9464)),
/// which asks the type for a legal or custom `FSHL`: that makes one for every
/// amount, and its expansion hides the shifts from the folds that ran on them.
fn funnel_by_one(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    if !matches!(dag.opcode(node), ISD::Or | ISD::Add) || dag.value_type(node) != EVT::I16 {
        return None;
    }
    let shift = |dag: &SelectionDAG, v: SDValue, op: ISD, by: u128| {
        (dag.opcode(v) == op && dag.constant(dag.operand(v, 1)) == Some(by)).then(|| dag.operand(v, 0))
    };
    let (x, y) = (dag.operand(node, 0), dag.operand(node, 1));
    for (left, right) in [(x, y), (y, x)] {
        if let (Some(a), Some(b)) = (shift(dag, left, ISD::Shl, 1), shift(dag, right, ISD::Srl, 15)) {
            return Some(dag.get_node(mosisd::FSHL1, EVT::I16, &[a, b]));
        }
        if let (Some(a), Some(b)) = (shift(dag, left, ISD::Shl, 15), shift(dag, right, ISD::Srl, 1)) {
            return Some(dag.get_node(mosisd::FSHR1, EVT::I16, &[a, b]));
        }
    }
    None
}

/// `x + (y & 1)` of a byte: `y >> 1` and the bit that leaves, the carry of one
/// `lsr`, added to `x` by an add with carry. A loop that counts the bits of a
/// byte (`c += x & 1; x >>= 1`) was `txa; and #1; clc; adc c; sta c; txa; lsr
/// a; tax`: the shift and the bit were two instructions on `x`. The plain shift
/// of `y` by one, if the function has one, is the value of the same node.
///
/// The pin's analogue is the target's `combineAddOrSubToADCOrSBB`
/// ([X86ISelLowering.cpp#L53776](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L53776),
/// `X + (Y & 1)` to `ADC X, 0` on the flags `LowerAndToBT`
/// ([L24380](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L24380))
/// makes of the bit). DEVIATE 6502-SRL1C (owner 6502, exit 2027-03-31): there
/// the bit test is its own instruction (`BT`); here it is made by the shift, a
/// node of two results merged with the shift that uses the same operand, as the
/// pin merges a divide and a remainder into `UDIVREM` (`useDivRem`,
/// [DAGCombiner.cpp#L5181](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L5112)).
/// Bytes only. Measured 2026-12-28 without it: 170 programs the same, none has
/// the shape; two such loops and a sum, 45 instructions for 32 at -Os. Exit: a
/// word shift by one reads the carry the same way (`FSHR1`).
fn low_bit_in_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    if dag.value_type(node) != EVT::I8 {
        return None;
    }
    let low_bit = |dag: &SelectionDAG, v: SDValue| {
        (dag.opcode(v) == ISD::And && dag.has_one_use(v.node))
            .then(|| {
                let (a, b) = (dag.operand(v, 0), dag.operand(v, 1));
                if dag.constant(b) == Some(1) {
                    Some(a)
                } else if dag.constant(a) == Some(1) {
                    Some(b)
                } else {
                    None
                }
            })
            .flatten()
    };
    let (x, y) = [(0, 1), (1, 0)]
        .into_iter()
        .find_map(|(x, b)| low_bit(dag, dag.operand(node, b)).map(|y| (dag.operand(node, x), y)))?;
    if dag.value_type(y) != EVT::I8 {
        return None;
    }
    let shifted = dag.get_node_multi(mosisd::SRL1C, &[EVT::I8, EVT::I1], &[y]);
    let plain: Vec<u32> = dag
        .users(y)
        .filter(|&user| {
            let v = SDValue { node: user, res: 0 };
            dag.opcode(v) == ISD::Srl && dag.operand(v, 0) == y && dag.constant(dag.operand(v, 1)) == Some(1)
        })
        .collect();
    for user in plain {
        dag.replace_all_uses_with(SDValue { node: user, res: 0 }, SDValue { node: shifted.node, res: 0 });
    }
    let zero = dag.get_constant(0, EVT::I8);
    let carry = SDValue { node: shifted.node, res: 1 };
    let sum = dag.get_node_multi(ISD::UAddOCarry, &[EVT::I8, EVT::I1], &[x, zero, carry]);
    Some(SDValue { node: sum.node, res: 0 })
}

/// `x + sext(a <u b)` and `x - zext(a <u b)` in a word of two or more bytes:
/// the borrow of `a - b`, subtracted from `x` by a subtract with borrow. A
/// split 64-bit subtract is `lo = a - b`, `hi = (ah - bh) + sext(a <u b)`; the
/// compare was a chain of its own and its result a byte.
///
/// The pin's analogue is the target's `combineAddOrSubToADCOrSBB`
/// ([X86ISelLowering.cpp#L53776](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L53776),
/// `X +- setcc(B)` to `ADC`/`SBB`), the compare and the subtract sharing the
/// flags by CSE. The generic combiner only reads a carry off an existing
/// `usubo` (`getAsCarry`,
/// [DAGCombiner.cpp#L3404](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L3404)).
/// Here the `usubo` replaces the subtract `a - b` and gives the borrow.
fn borrow_of_ult(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if !matches!(vt, EVT::I32 | EVT::I64) {
        return None;
    }
    let (x, extended) = match dag.opcode(node) {
        ISD::Add => [(0, 1), (1, 0)]
            .into_iter()
            .map(|(x, e)| (dag.operand(node, x), dag.operand(node, e)))
            .find(|&(_, e)| dag.opcode(e) == ISD::SignExtend)?,
        ISD::Sub if dag.opcode(dag.operand(node, 1)) == ISD::ZeroExtend => (dag.operand(node, 0), dag.operand(node, 1)),
        _ => return None,
    };
    let compare = dag.operand(extended, 0);
    if dag.opcode(compare) != ISD::SetCC
        || !matches!(
            dag.node(dag.operand(compare, 2)).data,
            NodeData::CondCode(CondCode::SetULt)
        )
    {
        return None;
    }
    let (a, b) = (dag.operand(compare, 0), dag.operand(compare, 1));
    if dag.value_type(a) != vt {
        return None;
    }
    let difference = dag.get_node_multi(ISD::USubO, &[vt, EVT::I1], &[a, b]);
    // the subtract of the same operands is the difference of the `usubo`
    let plain: Vec<u32> = dag.users(a).filter(|&user| dag.opcode(SDValue { node: user, res: 0 }) == ISD::Sub).collect();
    for user in plain {
        if dag.operand(SDValue { node: user, res: 0 }, 1) == b && dag.operand(SDValue { node: user, res: 0 }, 0) == a {
            dag.replace_all_uses_with(SDValue { node: user, res: 0 }, SDValue { node: difference.node, res: 0 });
        }
    }
    let borrow = SDValue { node: difference.node, res: 1 };
    let (p, q) = if dag.opcode(x) == ISD::Sub && dag.has_one_use(x.node) {
        (dag.operand(x, 0), dag.operand(x, 1))
    } else {
        (x, dag.get_constant(0, vt))
    };
    let result = dag.get_node_multi(ISD::USubOCarry, &[vt, EVT::I1], &[p, q, borrow]);
    Some(SDValue { node: result.node, res: 0 })
}

/// `zext a + zext b + c` in a word, `c` a bit (the carry of the byte add
/// before): `adc` on the bytes, its carry the high byte. The word add was
/// split into two byte adds and a third for the bit, each carry a byte of its
/// own, 20 instructions where `lda; adc; sta` is 3.
///
/// DEVIATE 6502-9: the pin has no fold from a word sum of bytes to the byte
/// add with carry (an 8-bit target splits the word and the pieces stay). Exit:
/// an `ADDCARRY` fold in the shared combiner's `visitADD`.
fn widened_add_with_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (low, carry) = byte_sum_with_carry(dag, node)?;
    let high = dag.get_node(ISD::ZeroExtend, EVT::I8, &[carry]);
    Some(dag.get_node(ISD::BuildPair, EVT::I16, &[low, high]))
}

/// The low byte and the carry of the byte add that a word sum of that shape
/// is.
fn byte_sum_with_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<(SDValue, SDValue)> {
    if dag.value_type(node) != EVT::I16 || dag.opcode(node) != ISD::Add {
        return None;
    }
    let mut leaves = Vec::new();
    sum_terms(dag, node, &mut leaves);
    // the carry of a sum like this one, still a word sum: the sum it is, so
    // that the bit is known to be one
    for leaf in &mut leaves {
        if dag.opcode(*leaf) == ISD::Srl && dag.constant(dag.operand(*leaf, 1)) == Some(8) {
            if let Some((_, carry)) = byte_sum_with_carry(dag, dag.operand(*leaf, 0)) {
                *leaf = dag.get_node(ISD::ZeroExtend, EVT::I16, &[carry]);
            }
        }
    }
    let [x, y, z] = leaves[..] else { return None };
    let bit = |dag: &SelectionDAG, term: SDValue| masked_value_is_zero(dag, term, 0xFFFE);
    let byte =
        |dag: &SelectionDAG, term: SDValue| masked_value_is_zero(dag, term, 0xFF00) || is_any_extended_byte(dag, term);
    let (a, b, c) =
        [(x, y, z), (x, z, y), (y, z, x)].into_iter().find(|&(a, b, c)| bit(dag, c) && byte(dag, a) && byte(dag, b))?;
    let low = |dag: &mut SelectionDAG, term: SDValue| match dag.opcode(term) {
        ISD::ZeroExtend if dag.value_type(dag.operand(term, 0)) == EVT::I8 => dag.operand(term, 0),
        _ => dag.get_node(ISD::Truncate, EVT::I8, &[term]),
    };
    let (a, b) = (low(dag, a), low(dag, b));
    let carry = carry_in(dag, c);
    let sum = dag.get_node_multi(ISD::UAddOCarry, &[EVT::I8, EVT::I1], &[a, b, carry]);
    Some((SDValue { node: sum.node, res: 0 }, SDValue { node: sum.node, res: 1 }))
}

/// A byte widened with undefined high bits (`any_extend`, or a load that
/// extends that way): zero is one of the values those bits may have, so it is
/// a byte as `zext` is. `SimplifyDemandedBits` turns a `zext` into one
/// wherever the sum's high byte is not read.
fn is_any_extended_byte(
    dag: &SelectionDAG,
    term: SDValue,
) -> bool {
    match dag.opcode(term) {
        ISD::AnyExtend => dag.value_type(dag.operand(term, 0)) == EVT::I8,
        ISD::Load => {
            term.res == 0
                && matches!(
                    dag.node(term).data,
                    NodeData::Mem(info) if info.ext == Some(LoadExt::ExtLoad) && info.mem_vt == EVT::I8
                )
        }
        _ => false,
    }
}

/// `x + zext(*p)` and `x - zext(*p)` in a word, the byte loaded by nothing
/// else: the low bytes add or subtract with the load as the operand, the high
/// byte takes the carry (`adc #0`), as the pin's legalizer expands the word of
/// an 8-bit target (`ExpandIntRes_ADDSUB`,
/// [LegalizeIntegerTypes.cpp#L3725](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeIntegerTypes.cpp#L3725),
/// the operand's half a zero). Left a word op, the byte was loaded into a cell
/// for the word's second operand (`a - *p`: `lda (p); sta t; sec; lda a; sbc t`
/// where `sec; lda a; sbc (p)` is the byte op: 17 B, 13 B).
///
/// DEVIATE 6502-ZBYTE (owner 6502, exit 2027-03-31): the word is legal here (a
/// pair of byte cells), so the pin's legalizer never splits it. An address (`p
/// + zext(*q)` read by a load or a store) stays a word add, which `MOSIdx`
/// matches as `(p),y`. Measured 2026-12-28 without it (170 programs):
/// -Os +2 B and +4,000 clk, -O2 +5 B and +144 clk. Exit: the word
/// add and subtract expand as the pin's do.
fn word_with_loaded_byte(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let sub = dag.opcode(node) == ISD::Sub;
    if dag.value_type(node) != EVT::I16 || !matches!(dag.opcode(node), ISD::Add | ISD::Sub) {
        return None;
    }
    let loaded = |dag: &SelectionDAG, term: SDValue| {
        term.res == 0
            && dag.opcode(term) == ISD::Load
            && dag.users(term).take(2).count() == 1
            && matches!(
                dag.node(term).data,
                NodeData::Mem(info) if info.ext == Some(LoadExt::ZExtLoad) && info.mem_vt == EVT::I8
            )
    };
    let (x, b) = match (dag.operand(node, 0), dag.operand(node, 1)) {
        (x, b) if loaded(dag, b) => (x, b),
        (b, x) if !sub && loaded(dag, b) => (x, b),
        _ => return None,
    };
    // `p + zext(*q)` that is a pointer stays a word: `(p),y` matches it
    let is_address = |dag: &SelectionDAG, user: u32| {
        let user = SDValue { node: user, res: 0 };
        match dag.opcode(user) {
            ISD::Load => dag.operand(user, 1) == node,
            ISD::Store => dag.operand(user, 2) == node,
            _ => false,
        }
    };
    if dag.users(node).any(|user| is_address(dag, user)) {
        return None;
    }
    let eight = dag.get_constant(8, EVT::I16);
    let high = dag.get_node(ISD::Srl, EVT::I16, &[x, eight]);
    let (x_low, x_high) = (dag.get_node(ISD::Truncate, EVT::I8, &[x]), dag.get_node(ISD::Truncate, EVT::I8, &[high]));
    let low_byte = dag.get_node(ISD::Truncate, EVT::I8, &[b]);
    let zero = dag.get_constant(0, EVT::I8);
    let (first, next) = if sub { (ISD::USubO, ISD::USubOCarry) } else { (ISD::UAddO, ISD::UAddOCarry) };
    let low = dag.get_node_multi(first, &[EVT::I8, EVT::I1], &[x_low, low_byte]);
    let carry = SDValue { node: low.node, res: 1 };
    let high = dag.get_node_multi(next, &[EVT::I8, EVT::I1], &[x_high, zero, carry]);
    Some(dag.get_node(
        ISD::BuildPair,
        EVT::I16,
        &[SDValue { node: low.node, res: 0 }, SDValue { node: high.node, res: 0 }],
    ))
}

/// `(zext (0 - y) << 8) - b` of a word, `y` a byte, is `0 - ((zext y << 8) +
/// b)`: the shift drops the bits where `0 - y` and `0 - (y << 8)` differ.
/// `instcombine` narrows `0 - (hi << 8 | lo)` to the first form; the negation
/// outside lets `out + (0 - w)` be `out - w`, one borrow chain over the two
/// loaded bytes, not a negation chain and an add chain (lz4 -O2 335 -> 320 B).
///
/// DEVIATE 6502-NEG-SHIFT (owner 6502, exit 2027-03-13, measured 2026-12-24 in
/// deviation-card-6502-2026-12-24): the pin's legalizer splits the narrowed
/// form into byte lanes and combines them; the word stays whole here (see
/// [`word_with_loaded_byte`]). Measured 2026-12-01 by pinning the fold (llc
/// 0d2de4a353): no change on the 81 corpus programs at any level; the lz4 exit
/// test goes from 312 B to 322 B and `back_offset.rs` from one subtract chain
/// to 2 `adc` (38 B). Exit: the pin's fold passes both tests, or the corpus
/// holds a program they differ on.
fn negated_high_byte_minus(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    if dag.value_type(node) != EVT::I16 {
        return None;
    }
    let (shifted, b) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.opcode(shifted) != ISD::Shl || dag.constant(dag.operand(shifted, 1)) != Some(8) {
        return None;
    }
    let extended = dag.operand(shifted, 0);
    if !matches!(dag.opcode(extended), ISD::ZeroExtend | ISD::AnyExtend) {
        return None;
    }
    let negated = dag.operand(extended, 0);
    if dag.value_type(negated) != EVT::I8
        || dag.opcode(negated) != ISD::Sub
        || !dag.is_null_constant(dag.operand(negated, 0))
    {
        return None;
    }
    let y = dag.operand(negated, 1);
    let y = dag.get_node(ISD::ZeroExtend, EVT::I16, &[y]);
    let eight = dag.get_constant(8, EVT::I8);
    let high = dag.get_node(ISD::Shl, EVT::I16, &[y, eight]);
    let sum = dag.get_node(ISD::Add, EVT::I16, &[high, b]);
    let zero = dag.get_constant(0, EVT::I16);
    Some(dag.get_node(ISD::Sub, EVT::I16, &[zero, sum]))
}

/// `(zext x) << c` of a byte `x` to a word, `c` of 6 or 7: the pieces are
/// `x << c` and `x >> (8 - c)`, eight single-bit steps in all (and for 7 the
/// `lowbit`/`topbit` forms), where a word shift is `c` passes over two bytes.
/// `y << 7` for a row of 128 bytes was a loop of seven `asl; rol`.
///
/// DEVIATE 6502-SHL-PIECES (owner 6502, exit 2027-03-13): the pin
/// leaves a word shift to the legalizer, whose steps are the word's; it has no
/// byte lanes to split into.
/// Off minus on, 6502 sim65, tests/run/c, 162 programs: 0 cells at Os, O1 and
/// O2; the corpus has no such shape; 86 vs 89 asm lines on 4 hand shapes
/// (reach proven: the first case came out identical). Renewed 2026-12-15, exit
/// 2027-03-13, re-measure by 2027-01-14, owner 6502.
fn shifted_byte_in_pieces(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (extended, amount) = (dag.operand(node, 0), dag.constant(dag.operand(node, 1))?);
    if dag.value_type(node) != EVT::I16
        || dag.opcode(extended) != ISD::ZeroExtend
        || dag.value_type(dag.operand(extended, 0)) != EVT::I8
        || !(6..=7).contains(&amount)
    {
        return None;
    }
    let x = dag.operand(extended, 0);
    let (up, down) = (dag.get_constant(amount, EVT::I8), dag.get_constant(8 - amount, EVT::I8));
    let low = dag.get_node(ISD::Shl, EVT::I8, &[x, up]);
    let high = dag.get_node(ISD::Srl, EVT::I8, &[x, down]);
    let low = dag.get_node(ISD::ZeroExtend, EVT::I16, &[low]);
    let high = dag.get_node(ISD::ZeroExtend, EVT::I16, &[high]);
    let eight = dag.get_constant(8, EVT::I8);
    let high = dag.get_node(ISD::Shl, EVT::I16, &[high, eight]);
    Some(dag.get_node(ISD::Or, EVT::I16, &[low, high]))
}

/// A long shifted by 2, 9 or 10 bits: one-bit steps (a byte first, for 9 and
/// 10), each a carry chain through the words (`asl; rol; rol; rol`). The type
/// legalizer shifted each word by the whole count and joined the words with
/// `ora` (`x << 2` 34 B, the chain 25; `x << 9` 36 B, 24).
///
/// Pass: the pin's `ExpandShiftByConstant` splits a long into two word shifts
/// and an `srl` of the other (a loop of word shifts for each, `x << 4` 220
/// clocks). Translation: llvm-mos `MOSLegalizerInfo::legalizeShiftRotate`
/// ([MOSLegalizerInfo.cpp](https://github.com/llvm-mos/llvm-mos/blob/main/llvm/lib/Target/MOS/MOSLegalizerInfo.cpp)):
/// bytes first, then one bit at a time (`G_SHLE`/`G_LSHRE`) through all the
/// bytes, or from 5 bits a byte more the other way (`shouldOverCorrect`).
///
/// DEVIATE 6502-LONG-SHIFT (owner 6502, exit 2027-03-13, re-measure by
/// 2027-01-14): up to two bits at -O1 and above (none at -Os), and the
/// over-corrected form (5 to 7 bits) only in a function a speed level tunes
/// (-O2, -O3). Renewed 2026-12-16, 162 programs, off minus on: -O1 20 cells
/// +547 B / +11,537 clk, -O2 29 cells +953 B / +17,156,085 clk, -O3 29 cells
/// +1,109 B / +17,155,999 clk. At -Os (bytes first) 17 cells were 219 B larger
/// with the chain, +50,342 clk off: no long shift is a chain at -Os.
///
/// The inequality is `shouldOverCorrect`'s with the form's own cost: `bits`
/// steps over the four bytes against `8 - bits` the other way (the same four
/// bytes: the dropped byte is shifted alone, not in a widened fifth), so the
/// byte move pays from 5 bits. llvm-mos also chains 3 and 4 bits; here the
/// word shifts of the pin's expansion are as short there and the chain adds
/// temporaries and a text the outliner shares less (measured over the 81
/// programs: nothing gained, bytes and clocks lost in two). At -Os and -O1 a
/// step is 8 B unrolled where `shift_forms` makes a loop of the words' shifts
/// (13 B whatever the count), and the 81 programs got 56 to 213 B larger;
/// those levels wait for a loop form of the chain. After a byte (9 to 15 bits)
/// the words' own shifts are shorter than the chain for 5 to 7 bits.
fn long_shift_in_bytes(
    dag: &mut SelectionDAG,
    node: SDValue,
    sized: bool,
    at_size_level: bool,
) -> Option<SDValue> {
    if at_size_level || dag.value_type(node) != EVT::I32 {
        return None;
    }
    let c = dag.constant(dag.operand(node, 1))?;
    let (bytes, bits) = (c / 8, c % 8);
    // one step is the funnel `funnel_by_one` makes; in a function tuned for
    // size only up to two bits are chains (see above)
    let most = if sized || bytes == 1 || !should_over_correct(bits) { 2 } else { 7 };
    if c < 2 || bytes > 1 || !(1..=most).contains(&bits) {
        return None;
    }
    let left = dag.opcode(node) == ISD::Shl;
    let x = dag.operand(node, 0);
    let moved = if bytes == 0 {
        x
    } else {
        let eight = dag.get_constant(8, EVT::I8);
        dag.get_node(if left { ISD::Shl } else { ISD::Srl }, EVT::I32, &[x, eight])
    };
    if should_over_correct(bits) {
        return Some(over_corrected_shift(dag, moved, left, bits));
    }
    Some(shifted_by_single_steps(dag, moved, left, bits))
}

/// Whether a long shifted by `bits` (under eight) is a byte move and `8 -
/// bits` steps the other way, with the byte that leaves put back, rather than
/// `bits` steps: `shouldOverCorrect`, `bits * 4 > (8 - bits) * 5` for four
/// bytes (5 to 7).
///
/// Translation: llvm-mos `shouldOverCorrect`
/// ([MOSLegalizerInfo.cpp](https://github.com/llvm-mos/llvm-mos/blob/main/llvm/lib/Target/MOS/MOSLegalizerInfo.cpp)).
fn should_over_correct(bits: u128) -> bool {
    bits * 4 > (8 - bits) * 5
}

/// `x << n` as `((x << 8) >> (8 - n)) | ((b3 << n) << 24)` and `x >> n` as
/// `((x >> 8) << (8 - n)) | (b0 >> n)`: the byte move is free, the steps the
/// other way are `8 - n`, and the byte the move dropped is shifted alone
/// (llvm-mos widens the long by a byte to keep it in the chain: the same
/// bytes, the last of them in `a`). The move comes first: a shift by a byte
/// after the steps is folded into the step's own word shift by the generic
/// combine, which made one word shift of seven passes (`ldx #7; asl; rol`).
fn over_corrected_shift(
    dag: &mut SelectionDAG,
    x: SDValue,
    left: bool,
    bits: u128,
) -> SDValue {
    let back = 8 - bits;
    // the long moved a byte, its words made of the bytes of `x`
    let byte = |dag: &mut SelectionDAG, at: u128| {
        let shifted = if at == 0 {
            x
        } else {
            let by = dag.get_constant(8 * at, EVT::I8);
            dag.get_node(ISD::Srl, EVT::I32, &[x, by])
        };
        dag.get_node(ISD::Truncate, EVT::I8, &[shifted])
    };
    let zero = dag.get_constant(0, EVT::I8);
    let (b0, b1, b2, b3) = (byte(dag, 0), byte(dag, 1), byte(dag, 2), byte(dag, 3));
    let (low, high) = if left {
        (dag.get_node(ISD::BuildPair, EVT::I16, &[zero, b0]), dag.get_node(ISD::BuildPair, EVT::I16, &[b1, b2]))
    } else {
        (dag.get_node(ISD::BuildPair, EVT::I16, &[b1, b2]), dag.get_node(ISD::BuildPair, EVT::I16, &[b3, zero]))
    };
    let steps = stepped_words(dag, low, high, !left, back);
    let amount = dag.get_constant(bits, EVT::I8);
    if left {
        let top = dag.get_constant(24, EVT::I8);
        let high = dag.get_node(ISD::Shl, EVT::I8, &[b3, amount]);
        let high = dag.get_node(ISD::ZeroExtend, EVT::I32, &[high]);
        let high = dag.get_node(ISD::Shl, EVT::I32, &[high, top]);
        dag.get_node(ISD::Or, EVT::I32, &[steps, high])
    } else {
        let low = dag.get_node(ISD::Srl, EVT::I8, &[b0, amount]);
        let low = dag.get_node(ISD::ZeroExtend, EVT::I32, &[low]);
        dag.get_node(ISD::Or, EVT::I32, &[steps, low])
    }
}

/// `value` of a long shifted `by` times one bit, as its two words: each step
/// is one shift of the word that gives up a bit and `FSHL1`/`FSHR1` for the
/// word that takes it. A shift of a shift is not folded back into one: the
/// words are not a shift of the long.
fn shifted_by_single_steps(
    dag: &mut SelectionDAG,
    value: SDValue,
    left: bool,
    by: u128,
) -> SDValue {
    let sixteen = dag.get_constant(16, EVT::I8);
    let upper = dag.get_node(ISD::Srl, EVT::I32, &[value, sixteen]);
    let low = dag.get_node(ISD::Truncate, EVT::I16, &[value]);
    let high = dag.get_node(ISD::Truncate, EVT::I16, &[upper]);
    stepped_words(dag, low, high, left, by)
}

/// [`shifted_by_single_steps`] of the long whose words are `low` and `high`.
fn stepped_words(
    dag: &mut SelectionDAG,
    mut low: SDValue,
    mut high: SDValue,
    left: bool,
    by: u128,
) -> SDValue {
    let one = dag.get_constant(1, EVT::I8);
    for _ in 0..by {
        (low, high) = if left {
            (dag.get_node(ISD::Shl, EVT::I16, &[low, one]), dag.get_node(mosisd::FSHL1, EVT::I16, &[high, low]))
        } else {
            (dag.get_node(mosisd::FSHR1, EVT::I16, &[high, low]), dag.get_node(ISD::Srl, EVT::I16, &[high, one]))
        };
    }
    dag.get_node(ISD::BuildPair, EVT::I32, &[low, high])
}

/// One half of a `BuildPair`: `trunc` of it is the low piece, and `srl` of it
/// by the width of a piece is the high piece, extended.
fn half_of_pair(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let pair = dag.operand(node, 0);
    if dag.opcode(pair) != ISD::BuildPair {
        return None;
    }
    let (low, high) = (dag.operand(pair, 0), dag.operand(pair, 1));
    let piece = dag.value_type(low);
    let vt = dag.value_type(node);
    match dag.opcode(node) {
        ISD::Truncate if vt == piece => Some(low),
        ISD::Srl if dag.constant(dag.operand(node, 1)) == Some(u128::from(piece.size_in_bits())) => {
            Some(dag.get_zext_or_trunc(high, vt))
        }
        _ => None,
    }
}

/// The leaves of a tree of word adds, an inner add only where nothing else
/// reads it.
fn sum_terms(
    dag: &SelectionDAG,
    node: SDValue,
    leaves: &mut Vec<SDValue>,
) {
    for at in 0..2 {
        let term = dag.operand(node, at);
        if dag.opcode(term) == ISD::Add && dag.value_type(term) == EVT::I16 && dag.has_one_use(term.node) {
            sum_terms(dag, term, leaves);
        } else {
            leaves.push(term);
        }
    }
}

/// A word known to be 0 or 1 as the carry going into an add: the carry of an
/// earlier add it was extended from, or any other bit as the carry of adding
/// 255 to its byte (a bit is a carry only where an add made it).
fn carry_in(
    dag: &mut SelectionDAG,
    term: SDValue,
) -> SDValue {
    let mut bit = term;
    if dag.opcode(bit) == ISD::Srl
        && dag.constant(dag.operand(bit, 1)) == Some(8)
        && dag.opcode(dag.operand(bit, 0)) == ISD::BuildPair
    {
        bit = dag.operand(dag.operand(bit, 0), 1);
    }
    while dag.opcode(bit) == ISD::ZeroExtend {
        bit = dag.operand(bit, 0);
    }
    let made_by_add = bit.res == 1
        && dag.value_type(bit) == EVT::I1
        && matches!(
            dag.opcode(bit),
            ISD::UAddO | ISD::UAddOCarry | ISD::USubO | ISD::USubOCarry
        );
    if made_by_add {
        return bit;
    }
    let byte = dag.get_zext_or_trunc(bit, EVT::I8);
    let all = dag.get_constant(255, EVT::I8);
    let sum = dag.get_node_multi(ISD::UAddO, &[EVT::I8, EVT::I1], &[byte, all]);
    SDValue { node: sum.node, res: 1 }
}

/// The signed binary digits of an odd `m` with no two neighbours set (the
/// non-adjacent form), lowest first: `(exponent, +1 or -1)`.
fn non_adjacent_form(mut m: u128) -> Vec<(u32, bool)> {
    let mut digits = Vec::new();
    let mut exponent = 0;
    while m != 0 {
        if m & 1 == 1 {
            let plus = m & 3 == 1;
            digits.push((exponent, plus));
            m = if plus { m - 1 } else { m + 1 };
        }
        m >>= 1;
        exponent += 1;
    }
    digits
}

/// `x * m` for an odd `m` of three signed digits, as two adds in Horner form:
/// `(((x << a) +- x) << b) +- x`, then `<< zeros`, negated for a negative
/// constant. Fewer shifted bits of the two forms (binary `8 + 2 + 1`, or
/// non-adjacent `16 - 4 - 1`).
///
/// DEVIATE 6502-MUL-SYNTH (owner 6502, exit 2027-03-31): the pin decomposes
/// `2^N +- 2^M` only and leaves the general case as a TODO
/// ([DAGCombiner.cpp#L5024](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L5024):
/// "a target set limit on number of ops and a callback to determine that
/// sequence"). Here the limit is two adds, on a 32-bit value (`__mulsi3`, 2,200
/// clocks a call; a byte or word multiply is a call of a few bytes and the
/// steps cost 7 to 38). Source: gcc's `synth_mult` (expmed.cc), bounded. It
/// runs only in `mulimage`'s re-selection, which keeps it when no multiply call
/// is left in the module and the bytes and clocks of the level pay. Measured
/// 2026-12-28 without it (170 programs): -O2 -264 B and +225,833 clk, -Os
/// the same code. Exit: the shared combine reads the sequence from a target
/// hook.
fn synthesized_mul(
    dag: &mut SelectionDAG,
    x: SDValue,
    magnitude: u128,
    zeros: u32,
    negative: bool,
    vt: EVT,
    synthesize: bool,
) -> Option<SDValue> {
    if !synthesize || vt != EVT::I32 {
        return None;
    }
    let binary: Vec<(u32, bool)> = (0..128).filter(|bit| magnitude >> bit & 1 == 1).map(|bit| (bit, true)).collect();
    let signed_digits = non_adjacent_form(magnitude);
    let mut digits = match (binary.len() == 3, signed_digits.len() == 3) {
        (true, true) if binary[2].0 <= signed_digits[2].0 => binary,
        (_, true) => signed_digits,
        (true, false) => binary,
        _ => return None,
    };
    digits.reverse(); // highest exponent first
    let width = vt.size_in_bits();
    if digits[0].0 + zeros >= width {
        return None;
    }
    let shift = |dag: &mut SelectionDAG, value: SDValue, by: u32| {
        let by = dag.get_constant(u128::from(by), EVT::I8);
        dag.get_node(ISD::Shl, vt, &[value, by])
    };
    let op = |plus: bool| if plus { ISD::Add } else { ISD::Sub };
    let first = shift(dag, x, digits[0].0 - digits[1].0);
    let mut result = dag.get_node(op(digits[1].1), vt, &[first, x]);
    result = shift(dag, result, digits[1].0 - digits[2].0);
    result = dag.get_node(op(digits[2].1), vt, &[result, x]);
    if zeros != 0 {
        result = shift(dag, result, zeros);
    }
    if negative {
        let zero = dag.get_constant(0, vt);
        result = dag.get_node(ISD::Sub, vt, &[zero, result]);
    }
    Some(result)
}

/// Whether `x * c` of `width` bits is expanded in line by `decompose_mul`
/// (a shift, or `(2^k +- 1) * 2^z`) and not left as a `__mulhi3` call. The
/// synthesis of `mulimage` (32 bits, a re-selection) is not counted.
pub fn mul_by_constant_stays_in_line(
    width: u32,
    c: i128,
    sized: bool,
) -> bool {
    let mut magnitude = c.unsigned_abs();
    if magnitude <= 1 || magnitude.is_power_of_two() {
        return true;
    }
    let zeros = magnitude.trailing_zeros();
    magnitude >>= zeros;
    let bits = match (magnitude - 1, magnitude + 1) {
        (below, _) if below.is_power_of_two() => below,
        (_, above) if above.is_power_of_two() => above,
        _ => return false,
    };
    let k = bits.trailing_zeros();
    if k + zeros >= width {
        return false;
    }
    !(width == 32 && sized && !(k + zeros >= 8 && (k + zeros) % 8 <= 1 && zeros % 8 == 0))
}

/// The steps of `x * c` where `mul_by_constant_stays_in_line`: the shifts and
/// the adds (or subtracts) `decompose_mul` emits, `((x << k) +- x) << z`;
/// `None` where it is a call.
pub fn in_line_multiply_steps(
    width: u32,
    c: i128,
) -> Option<(u32, u32)> {
    if !mul_by_constant_stays_in_line(width, c, false) {
        return None;
    }
    let magnitude = c.unsigned_abs();
    if magnitude <= 1 {
        return Some((0, 0));
    }
    let zeros = magnitude.trailing_zeros();
    let odd = magnitude >> zeros;
    if odd == 1 {
        return Some((zeros, 0));
    }
    let bits = if (odd - 1).is_power_of_two() { odd - 1 } else { odd + 1 };
    Some((bits.trailing_zeros() + zeros, 1))
}

/// `x * c` for `c = (2^k +- 1) * 2^z` as the pin's two runs of shift steps,
/// `(x << k+z) +- (x << z)`, or as one run and a shift of the sum,
/// `((x << k) +- x) << z`, whichever takes fewer steps; negated for a negative
/// `c`. Every step of a wide shift is a pass over each byte of the word, so
/// the steps are the cost; a shift of `x` the function already has is free
/// (the pin's runs share it by CSE: `b[y * 20 + x]` beside `a[y * 16 + x]`).
///
/// DEVIATE 6502-MUL-FACTOR (owner 6502, exit 2027-03-31): the pin has only the
/// first form
/// ([DAGCombiner.cpp#L5024](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L5024)).
/// Measured 2026-12-28 without it (170 programs): -Os +108 B, -O2 +532 B and
/// +170,264 clk. Exit: the shared combine reads the form from a target hook.
/// The constants covered are the pin's.
fn decompose_mul(
    dag: &mut SelectionDAG,
    node: SDValue,
    sized: bool,
    synthesize: bool,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if vt != EVT::I8 && vt != EVT::I16 && vt != EVT::I32 {
        return None;
    }
    let (x, c) = (dag.operand(node, 0), dag.operand(node, 1));
    let raw = dag.constant(c).filter(|_| !dag.is_opaque(c))?;
    let width = vt.size_in_bits();
    let signed = if raw >> (width - 1) & 1 == 1 { raw as i128 - (1i128 << width) } else { raw as i128 };
    let mut magnitude = signed.unsigned_abs();
    // a power of two is a shift, which `visitMUL` has already made
    if magnitude.is_power_of_two() {
        return None;
    }
    let zeros = magnitude.trailing_zeros();
    magnitude >>= zeros;
    let (add, bits) = match (magnitude - 1, magnitude + 1) {
        (below, _) if below.is_power_of_two() => (true, below),
        (_, above) if above.is_power_of_two() => (false, above),
        _ => return synthesized_mul(dag, x, magnitude, zeros, signed < 0, vt, synthesize),
    };
    let k = bits.trailing_zeros();
    if k + zeros >= width {
        return None;
    }
    // A long multiply is a call of about 59 bytes with its arguments. In a
    // function tuned for size the expansion has to be no longer, and measured
    // (x * C at -Os) it is only where a shift is whole bytes (`2^8 +- 1`,
    // `2^16 +- 1`, `2^24 +- 1`, also `2^9 +- 1`); `x * 3` is 74 bytes. At
    // speed it saves ~2200 clocks a multiply for ~15 bytes.
    if vt == EVT::I32 && !(k + zeros >= 8 && (k + zeros) % 8 <= 1 && zeros % 8 == 0) {
        if sized {
            return None;
        }
        // a call may be shorter beside the others:
        // `mulimage::call_when_it_pays`
        super::function::note_call_candidate();
    }
    let has = |dag: &SelectionDAG, by: u32| {
        by == 0
            || dag.users(x).any(|user| {
                let user = SDValue { node: user, res: 0 };
                dag.opcode(user) == ISD::Shl
                    && dag.operand(user, 0) == x
                    && dag.constant(dag.operand(user, 1)) == Some(u128::from(by))
            })
    };
    let steps = |dag: &SelectionDAG, by: u32| if has(dag, by) { 0 } else { by };
    let two_runs = steps(dag, k + zeros) + steps(dag, zeros);
    let one_run = steps(dag, k) + zeros;
    let shift = |dag: &mut SelectionDAG, value: SDValue, by: u32| {
        let by = dag.get_constant(u128::from(by), EVT::I8);
        dag.get_node(ISD::Shl, vt, &[value, by])
    };
    let op = if add { ISD::Add } else { ISD::Sub };
    let mut result = if one_run < two_runs {
        let sum = {
            let high = shift(dag, x, k);
            dag.get_node(op, vt, &[high, x])
        };
        if zeros == 0 { sum } else { shift(dag, sum, zeros) }
    } else {
        let high = shift(dag, x, k + zeros);
        let low = if zeros == 0 { x } else { shift(dag, x, zeros) };
        dag.get_node(op, vt, &[high, low])
    };
    if signed < 0 {
        let zero = dag.get_constant(0, vt);
        result = dag.get_node(ISD::Sub, vt, &[zero, result]);
    }
    Some(result)
}
