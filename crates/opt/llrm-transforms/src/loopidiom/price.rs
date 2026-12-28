//! What a loop and the fill or copy that would replace it cost, and which of
//! the two the target takes: the one place `LoopIdiomRecognize` asks.
//!
//! # How it works
//! A loop and its replacement each have a [`Cost`], in code bytes and in
//! clocks, summed from the target's two tables. A [`Judge`] compares the two:
//! bytes first at -Os; at speed clocks and bytes at the target's rate, neither
//! growing where it states no rate, or clocks alone where the target leaves
//! fills to the pin's rule (`Tuning::price_fills`).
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

/// Fills that would replace stores.
#[derive(Clone, Copy)]
pub(super) struct Fills {
    /// How many, each its own memset.
    pub count: i64,
    /// The bytes each stores, where the trips are known.
    pub each: Option<i64>,
    /// The cells the string instruction stores in all.
    pub cells: i64,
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
        Cost {
            bytes: trip_cost(context, layout, function, self.callees, blocks.iter(), &self.bytes, true),
            clocks: trips * trip_clocks(context, layout, function, self.callees, blocks.iter(), &self.clocks),
        }
    }

    /// `fills`: stores while they are within `Tuning::max_stores_per_memset`,
    /// else the string instruction.
    pub(super) fn filled(
        &self,
        layout: &DataLayout,
        fills: Fills,
    ) -> Cost {
        if fills.huge {
            return Cost {
                bytes: fills.count * self.bytes.huge_fill,
                clocks: fills.count * self.clocks.fill + fills.cells * self.clocks.fill_cell,
            };
        }
        let inline = fills.each.filter(|_| !fills.pattern).map(|bytes| InlineFills::of(layout, &self.clocks, bytes));
        match inline.filter(|inline| inline.stores() <= inline.max_stores) {
            Some(inline) => Cost {
                bytes: fills.count * inline.price(&self.bytes),
                clocks: fills.count * inline.price(&self.clocks),
            },
            None => Cost {
                bytes: fills.count * self.bytes.fill,
                clocks: fills.count * self.clocks.fill + fills.cells * self.clocks.fill_cell,
            },
        }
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
    /// A dword store carries the operand-size prefix: the target's word is
    /// 16 bits (m16); flat code has none.
    pub prefixed: bool,
}

impl InlineFills {
    pub(crate) fn of(
        layout: &DataLayout,
        costs: &OperationCosts,
        bytes: i64,
    ) -> Self {
        let word = layout.pointer(0).index_bits;
        let cell = if costs.memset_store > 0 { costs.memset_store } else { i64::from(word / 8).max(4) };
        Self { max_stores: costs.memset_stores, bytes, cell, prefixed: word < 32 }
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
        let prefix = if self.prefixed { self.bytes / 4 * prices.prefix } else { 0 };
        self.stores() * prices.store_immediate + prefix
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
