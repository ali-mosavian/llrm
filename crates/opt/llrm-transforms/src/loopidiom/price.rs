//! What a loop and the fill or copy that would replace it cost, and which of
//! the two the target takes: the one place `LoopIdiomRecognize` asks.
//!
//! # How it works
//! A loop and its replacement each have a [`Cost`], in code bytes and in
//! clocks, summed from the target's two tables. A [`Judge`] compares the two:
//! bytes first at -Os; at speed clocks and bytes at the target's rate, neither
//! growing where it states no rate, or clocks alone where the target leaves
//! fills to the pin's rule (`Tuning::price_fills`).
//! Without a trip count bytes decide.
//!
//! The pin prices no fill. What it always makes is made here too: a loop whose
//! stores are one fill, and at -O1 to -O3 on a target that does not price its
//! fills, every fill but one beside a computed store.
//!
//! # Example
//! Two arrays of 7 bytes zeroed by one loop are two memsets of two stores
//! each. At -Os the loop stays where its trip is fewer bytes than the four
//! stores (lru.c).
//!
//! # Used by
//! [`super::process`]; [`crate::profit`] and [`crate::loopunrollpass`] read the
//! trip and memset prices, [`crate::mergestores`] the copy's.

use llrm_mir::context::Context;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::memory::Callees;
use llrm_mir::module::{BlockId, Function, InstId};
use llrm_mir::opcode::Opcode;
use llrm_mir::target::OperationCosts;
use llrm_mir::types::Type;

use crate::lcssa::operations;
use crate::profit::{self, UNKNOWN_TRIPS};

/// Code bytes, and clocks over every trip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cost {
    pub bytes: i64,
    pub clocks: i64,
}

/// How a target weighs bytes against clocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Judge {
    /// -Os: bytes decide, clocks break a tie.
    Bytes,
    /// Thousandths of a clock a byte is worth.
    Rate(i64),
    /// Neither metric may grow.
    Neither,
    /// The pin's rule, which prices no fill: where one is asked for beyond it,
    /// clocks decide.
    Clocks,
}

impl Judge {
    /// Whether `string` is taken over `looped`.
    pub(super) fn takes(
        self,
        string: Cost,
        looped: Cost,
    ) -> bool {
        match self {
            Self::Bytes => (string.bytes, string.clocks) <= (looped.bytes, looped.clocks),
            Self::Rate(rate) => (looped.bytes - string.bytes) * rate >= (string.clocks - looped.clocks) * 1000,
            Self::Neither => string.bytes <= looped.bytes && string.clocks <= looped.clocks,
            Self::Clocks => string.clocks < looped.clocks,
        }
    }
}

/// The target's tables and its judge.
pub struct Prices<'a> {
    pub bytes: OperationCosts,
    pub clocks: OperationCosts,
    pub callees: &'a Callees,
    pub(super) judge: Judge,
}

/// A fill that would replace stores: one memset.
#[derive(Clone, Copy)]
pub(super) struct Fill {
    /// The stores of a trip that it replaces.
    pub stores: i64,
    /// The bytes they store.
    pub width: i64,
    /// Through a pointer whose step carries into its selector.
    pub huge: bool,
    /// Of a value no byte repeats.
    pub pattern: bool,
}

impl<'a> Prices<'a> {
    /// The prices of `target` at -Os (`size`), or at speed where `rated` says
    /// the level reads the target's rate.
    pub fn of(
        target: &dyn llrm_mir::target::Machine,
        callees: &'a Callees,
        size: bool,
        rated: bool,
    ) -> Self {
        let tuning = target.tuning();
        let rate = target.tti().filter(|_| rated).map_or(0, |tti| tti.speed_milliclocks_per_byte());
        let judge = match (size, rate) {
            (true, _) => Judge::Bytes,
            (false, 1..) => Judge::Rate(rate),
            (false, _) if tuning.price_fills => Judge::Neither,
            (false, _) => Judge::Clocks,
        };
        let stores = if size { tuning.max_stores_per_memset_opt_size } else { tuning.max_stores_per_memset };
        let of = |costs| OperationCosts { memset_stores: stores as i64, ..costs };
        Self { bytes: of(target.size_costs()), clocks: of(target.costs()), callees, judge }
    }

    /// Whether the target prices what the pin makes unasked.
    pub(super) fn weighs(&self) -> bool {
        self.judge != Judge::Clocks
    }

    /// Whether `string` is taken over `looped`, which runs `trips` trips:
    /// without them there are no clocks to weigh, and bytes decide.
    pub(super) fn takes(
        &self,
        string: Cost,
        looped: Cost,
        trips: Option<i64>,
    ) -> bool {
        trips.map_or(Judge::Bytes, |_| self.judge).takes(string, looped)
    }

    /// The loop over `blocks` for `trips` trips.
    pub(super) fn looped(
        &self,
        context: &Context,
        layout: &DataLayout,
        function: &Function,
        blocks: &[BlockId],
        trips: Option<i64>,
    ) -> Cost {
        let trips = trips.unwrap_or(UNKNOWN_TRIPS);
        let bytes = trip_cost(context, layout, function, self.callees, blocks.iter(), &self.bytes, true);
        let clocks = trip_clocks(context, layout, function, self.callees, blocks.iter(), &self.clocks);
        let widened = |costs: &OperationCosts| {
            let work = blocks.iter().flat_map(|&block| operations(function, block));
            work.map(|inst| widening(context, layout, function, inst, costs)).sum::<i64>()
        };
        // The counter is set once.
        Cost {
            bytes: self.bytes.r#move + bytes + widened(&self.bytes),
            clocks: self.clocks.r#move + trips * (clocks + widened(&self.clocks)),
        }
    }

    /// `fills` over `trips` trips.
    pub(super) fn filled<'f>(
        &self,
        layout: &DataLayout,
        fills: impl IntoIterator<Item = &'f Fill>,
        trips: Option<i64>,
    ) -> Cost {
        fills
            .into_iter()
            .map(|fill| self.fill(layout, fill, trips))
            .fold(
                Cost { bytes: 0, clocks: 0 },
                |sum, one| Cost { bytes: sum.bytes + one.bytes, clocks: sum.clocks + one.clocks },
            )
    }

    /// `fill`: stores while they are within `Tuning::max_stores_per_memset`,
    /// else the string instruction.
    fn fill(
        &self,
        layout: &DataLayout,
        fill: &Fill,
        trips: Option<i64>,
    ) -> Cost {
        let some = trips.unwrap_or(UNKNOWN_TRIPS);
        // `rep stos` of a pattern stores its own cells, of a byte dwords.
        let cells = if fill.pattern { some * fill.stores } else { (some * fill.width + 3) / 4 };
        let clocks = self.clocks.fill + cells * self.clocks.fill_cell;
        if fill.huge {
            return Cost { bytes: self.bytes.huge_fill, clocks };
        }
        trips
            .filter(|_| !fill.pattern)
            .map(|trips| InlineFills::of(layout, &self.clocks, trips * fill.width))
            .filter(|inline| inline.stores() <= inline.max_stores)
            .map_or(Cost { bytes: self.bytes.fill, clocks }, |inline| Cost {
                bytes: inline.price(&self.bytes),
                clocks: inline.price(&self.clocks),
            })
    }

    /// A copy of `length` bytes, or of `cell` bytes a trip for trips not
    /// known.
    pub(super) fn copied(
        &self,
        length: Option<i64>,
        cell: i64,
        backward: bool,
        huge: bool,
    ) -> Cost {
        let of = |costs: &OperationCosts, unknown: i64| match length {
            Some(length) => copy_price(costs, length, backward),
            None => string_copy(costs, unknown, backward) + costs.copy_variable,
        };
        // The string instruction is as many bytes whatever it copies.
        let bytes = if huge { self.bytes.huge_copy } else { of(&self.bytes, 0) };
        Cost { bytes, clocks: of(&self.clocks, UNKNOWN_TRIPS * cell) }
    }
}

/// What an integer load or store costs over the one access `profit` prices: one
/// more for each native integer past the first, and its dwords' prefixes.
fn widening(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    inst: InstId,
    costs: &OperationCosts,
) -> i64 {
    let one = function.instruction(inst);
    let (ty, access) = match one.opcode {
        Opcode::Load { .. } => (one.result.map(|value| function.value(value).ty), costs.load),
        Opcode::Store { .. } => (function.operand_type(context, one.operands[0]), costs.store),
        _ => return 0,
    };
    let Some(Type::Int(bits)) = ty.map(|ty| context.types.get(ty)) else { return 0 };
    let native = layout.largest_legal_integer();
    // A table in words (`native_bits`) counts them itself.
    let more = if costs.native_bits > 0 || native == 0 { 0 } else { bits.div_ceil(native).max(1) - 1 };
    i64::from(more) * access + prefixed_dwords(layout, i64::from(*bits / 8)) * costs.prefix
}

/// The dwords of `bytes` whose access carries the operand-size prefix: all
/// where the target's word is 16 bits (m16); flat code has none.
fn prefixed_dwords(
    layout: &DataLayout,
    bytes: i64,
) -> i64 {
    if layout.pointer(0).index_bits < 32 { bytes / 4 } else { 0 }
}

/// What one trip of the loop through `blocks` costs, in `costs`' units. In
/// bytes the loop's counter work is the step and its branch: the phi is a
/// register, the address an operand, the test the step's flags.
pub(crate) fn trip_cost<'a>(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    callees: &Callees,
    blocks: impl Iterator<Item = &'a BlockId>,
    costs: &OperationCosts,
    size: bool,
) -> i64 {
    trip_total(context, layout, function, callees, blocks, costs, size, true)
}

/// `trip_cost` in clocks: a jump to the next block is the layout's and runs
/// nothing, so a trip pays for its one conditional branch (matmul nib -O2: the
/// row-zeroing nest has two `br`s and one `jne`).
pub(crate) fn trip_clocks<'a>(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    callees: &Callees,
    blocks: impl Iterator<Item = &'a BlockId>,
    costs: &OperationCosts,
) -> i64 {
    trip_total(context, layout, function, callees, blocks, costs, true, false)
}

/// Whether `inst` is an instruction of its own in a trip's price: a phi is a
/// register, an address an operand, a compare the flags of the branch it feeds.
pub(crate) fn counted(
    function: &Function,
    inst: InstId,
) -> bool {
    !matches!(
        function.instruction(inst).opcode,
        Opcode::Phi | Opcode::GetElementPtr { .. } | Opcode::ICmp(_)
    )
}

fn trip_total<'a>(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    callees: &Callees,
    blocks: impl Iterator<Item = &'a BlockId>,
    costs: &OperationCosts,
    size: bool,
    jumps: bool,
) -> i64 {
    blocks
        .flat_map(|&block| operations(function, block))
        .filter(|&inst| {
            let one = function.instruction(inst);
            let jump = one.opcode == Opcode::Br && one.operands.len() == 1;
            (jumps || !jump) && (!size || counted(function, inst))
        })
        .map(|inst| profit::operation(context, layout, function, callees, inst, costs).unwrap_or(costs.add))
        .sum()
}

/// A fill the backend may store inline: `bytes` long, in stores of at most
/// `cell`, and the most stores a constant memset takes before it is a `rep
/// stos` (`Tuning::max_stores_per_memset`).
#[derive(Clone, Copy)]
pub(crate) struct InlineFills {
    pub max_stores: i64,
    pub bytes: i64,
    pub cell: i64,
    /// Its dwords that carry a prefix.
    pub prefixed: i64,
}

impl InlineFills {
    pub(crate) fn of(
        layout: &DataLayout,
        costs: &OperationCosts,
        bytes: i64,
    ) -> Self {
        let word = i64::from(layout.pointer(0).index_bits / 8);
        let cell = if costs.memset_store > 0 { costs.memset_store } else { word.max(4) };
        Self { max_stores: costs.memset_stores, bytes, cell, prefixed: prefixed_dwords(layout, bytes) }
    }

    /// Its stores: the widest, then one for each smaller size of the tail.
    pub(crate) fn stores(self) -> i64 {
        self.bytes / self.cell + i64::from((self.bytes % self.cell).count_ones())
    }

    /// What those stores cost in `prices`: a dword store carries the
    /// operand-size prefix where the target has one (`fill_is_smaller`).
    pub(crate) fn price(
        self,
        prices: &OperationCosts,
    ) -> i64 {
        self.stores() * prices.store_immediate + self.prefixed * prices.prefix
    }
}

/// What a copy of `length` bytes costs: the loads and stores isel expands it to
/// (`MEMCPY_MOVES` of them, a dword each, the odd bytes by their set bits),
/// else the string instruction.
pub(crate) fn copy_price(
    costs: &OperationCosts,
    length: i64,
    backward: bool,
) -> i64 {
    let pairs = length / 4 + i64::from((length % 4).count_ones());
    if pairs <= 8 { pairs * (costs.load + costs.store) } else { string_copy(costs, length, backward) }
}

fn string_copy(
    costs: &OperationCosts,
    length: i64,
    backward: bool,
) -> i64 {
    costs.copy + (length + 3) / 4 * costs.copy_cell + if backward { costs.direction } else { 0 }
}

#[cfg(test)]
#[path = "price_tests.rs"]
mod tests;
