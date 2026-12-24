//! Readonly constants the machine phases put in memory, one datum per
//! distinct bytes.
//!
//! # How it works
//! The selector and the machine phases that need a constant no instruction can
//! encode ask the pool for
//! a cell holding its bytes. [`Pool::cell`] returns a readonly segment
//! cell; asking again for the same bytes returns the same cell, so a
//! constant appears once however often it is used. Ids start at
//! the module's global count, past the ids of its own data objects.
//! [`narrowest`] gives a float constant in `f32` bytes when that
//! is exact (or the value is NaN), else in `f64` bytes, as GCC's
//! `compress_float_constant`.
//!
//! ```text
//!   fild-style load of integer 5      fld  dword [$K12]
//!   (Imm, not 0 or 1)           =>    ...
//!                                     data:  $K12: 00 00 A0 40
//! ```
//!
//! After the last function is assembled the driver
//! (`assemble.rs`) walks [`Pool::entries`] in first-asked order, names each
//! datum `$K<id>` and emits it with the module's other readonly data.
//!
//! # Example
//! `x * 2.5 + 1.25` on an f32: each constant is a pool cell (`seg:4`, `seg:5`)
//! in the selected LIR, and a datum in the listing. `; inserted` notes are
//! dropped.
//!
//! ```lir
//! v1 := fld [[bp+0x4]]
//! v2 := fld [[seg:4+0x0]]
//! v3 := fmul v1, v2
//! v4 := fld [[seg:5+0x0]]
//! v5 := fadd v3, v4
//! ```
//!
//! ```text
//! $K4 label byte
//! db 000h,000h,020h,040h
//! $K5 label byte
//! db 000h,000h,0a0h,03fh
//! ```
//!
//! `$K4` holds 2.5 and `$K5` 1.25, as f32 bytes.
//!
//! From `ISEL_DUMP=1 llrm-nib -O2 -fno-inline-functions
//! -fno-inline-functions-called-once -fno-ipa-cp-clone
//! -march=i386` of `fn scale(x: f32) -> f32`, stage `FarIndirectCalls` and
//! `-S`.
//!
//! # Used by
//! `isel.rs`, for each float constant it loads, and `floatassign.rs`: an
//! integer other than 0 or 1 converted to float becomes a load of its float
//! constant (0 and 1 use `fldz` and `fld1`). The pool is shared by every
//! function of a module, so `$K` names are module-wide.
//!
//! Tuned for size, `isel/matcher.rs` stores a double 0.0, -0.0, 1.0 or -1.0,
//! or a float 1.0, as `fldz`/`fld1` (and `fchs`) and an `fstp`
//! (`x87_store_pays`); a lone float 0.0 or -1.0 stays an integer store.
//!
//! # See also
//! GCC `force_const_mem`; [`crate::backend`]

use crate::backend::masm::{self, Datum};
use crate::model::ir::{Addr, Mem, Space};
use crate::support::hash::IndexMap;

#[derive(Clone, Debug, Default)]
pub struct Pool {
    first: i64,
    /// Ids handed out: the data' and the jump tables'.
    count: i64,
    entries: IndexMap<Vec<u8>, i64>,
    /// The module's global names and locality, made by the first function
    /// and shared by the rest (a table per function was quadratic).
    pub symbols: Option<Symbols>,
}

pub type Symbols = (std::rc::Rc<Vec<String>>, std::rc::Rc<Vec<bool>>);

impl Pool {
    /// Data object ids from `first` on are the pool's.
    #[must_use]
    pub fn new(first: i64) -> Self {
        Self { first, count: 0, entries: IndexMap::default(), symbols: None }
    }

    /// Whether a cell holding `bytes` exists already.
    #[must_use]
    pub fn holds(
        &self,
        bytes: &[u8],
    ) -> bool {
        let id = self.id_of(bytes);
        crate::backend::reads::note_pooled(bytes, id);
        id.is_some()
    }

    /// The id of the cell holding `bytes`, not logged.
    #[must_use]
    pub fn id_of(
        &self,
        bytes: &[u8],
    ) -> Option<i64> {
        self.entries.get(bytes).copied()
    }

    /// The ids handed out so far.
    #[must_use]
    pub fn count(&self) -> i64 {
        self.count
    }

    /// The id the next cell or table gets.
    #[must_use]
    pub fn next_id(&self) -> i64 {
        self.first + self.count
    }

    /// The constants taken since `mark` and the ids handed out: what a
    /// function took from the pool, for its reuse to take again.
    #[must_use]
    pub fn since(
        &self,
        mark: (usize, i64),
    ) -> (Vec<(Vec<u8>, i64)>, i64) {
        (self.entries.iter().skip(mark.0).map(|(bytes, id)| (bytes.clone(), *id)).collect(), self.count - mark.1)
    }

    /// `since`'s constants and ids taken again.
    pub fn take(
        &mut self,
        taken: &(Vec<(Vec<u8>, i64)>, i64),
    ) {
        self.entries.extend(taken.0.iter().cloned());
        self.count += taken.1;
    }

    /// The readonly cell holding `bytes`.
    pub fn cell(
        &mut self,
        bytes: Vec<u8>,
    ) -> Mem {
        let width = bytes.len() as u32;
        let found = self.entries.get(&bytes).copied();
        crate::backend::reads::note_pooled(&bytes, found);
        let id = match found {
            Some(id) => id,
            None => {
                crate::backend::reads::note_taken();
                let id = self.first + self.count;
                self.count += 1;
                self.entries.insert(bytes, id);
                id
            }
        };
        Mem { disp_width: 2, ..Mem::new(Some(Addr { index: id, ..Addr::new(Space::Segment, 0) }), width) }
    }

    /// The cells `body` names by id, with their bytes.
    #[must_use]
    pub fn named_by(
        &self,
        body: &crate::model::lir::LirBody,
    ) -> Vec<(Vec<u8>, i64)> {
        if self.entries.is_empty() {
            return Vec::new();
        }
        let named: std::collections::BTreeSet<i64> = body
            .insns()
            .iter()
            .filter_map(|one| one.what.as_ref())
            .flat_map(|what| what.dests.iter().chain(&what.sources))
            .filter_map(|place| place.address().and_then(|one| one.addr))
            .filter(|addr| addr.space == Space::Segment)
            .map(|addr| addr.index)
            .collect();
        self.entries.iter().filter(|(_, id)| named.contains(id)).map(|(bytes, id)| (bytes.clone(), *id)).collect()
    }

    /// The cells holding +0.0 or +1.0 (a float or a double), by the id of their
    /// address, and the x87 instruction that loads the same value with no
    /// memory operand: what an operation read from such a cell is made again
    /// by when its memory form cannot stay (`fpstack`). Not logged: a body
    /// looks up the cells it names, which it asked `cell` for.
    #[must_use]
    pub fn x87_cells(&self) -> crate::support::hash::HashMap<i64, &'static str> {
        self.entries
            .iter()
            .filter_map(|(bytes, &id)| {
                let value = match bytes.len() {
                    4 => f64::from(f32::from_le_bytes(bytes.as_slice().try_into().ok()?)),
                    8 => f64::from_le_bytes(bytes.as_slice().try_into().ok()?),
                    _ => return None,
                };
                x87_constant(value).filter(|(_, negated)| !negated).map(|(name, _)| (id, name))
            })
            .collect()
    }

    /// Where the pool is now, for [`Pool::rewind`]: what a selection that is
    /// not kept asked for goes with it.
    #[must_use]
    pub fn mark(&self) -> (usize, i64) {
        (self.entries.len(), self.count)
    }

    /// The pool as it was at `mark`, if only data were added since.
    pub fn rewind(
        &mut self,
        mark: (usize, i64),
    ) {
        self.entries.truncate(mark.0);
        self.count = mark.1;
    }

    /// A new jump table's id. Its entries are the final procedure's, written
    /// where the module is assembled: a body that was selected and not kept
    /// leaves an id nothing names.
    pub fn table(&mut self) -> i64 {
        crate::backend::reads::note_taken();
        let id = self.first + self.count;
        self.count += 1;
        id
    }

    /// Every datum and its data object id, in the order first asked for.
    pub fn entries(&self) -> impl Iterator<Item = (&[u8], i64)> {
        self.entries.iter().map(|(bytes, id)| (bytes.as_slice(), *id))
    }
}

/// `entries` with the 8-byte and wider ones first: each is on an 8-byte
/// boundary (a 486 takes 3 clocks more for a double off one: Intel486 data
/// sheet 240440-002, section 10.1 and Table 2.1), and after them the narrow
/// ones fill no gap.
pub fn wide_first<'a>(entries: impl Iterator<Item = (&'a [u8], i64)>) -> Vec<(&'a [u8], i64)> {
    let mut all: Vec<_> = entries.collect();
    all.sort_by_key(|(bytes, _)| bytes.len() < 8);
    all
}

/// [`wide_first`] with the narrow entries that fit the gap before the first
/// 8-byte one put in it, `at` being where the pool starts. DEVIATE KP1 (owner
/// x87, exit 2027-01-31, or when the pool goes in a section of its own, as the
/// pin's): the pin's `emitConstantPool` puts the pool in its own section (ELF:
/// one mergeable `.rodata.cstN` a size), aligned once to its widest entry, so
/// no writable object sits before the first constant and there is no gap to
/// fill (entries keep pool-index order, padded to their own alignment: no sort
/// either). Ours shares the data segment with the globals (DOS, at speed: -Os
/// orders `.data` as a whole), so an 8-aligned double after a dword global
/// padded 4 bytes. Measured 2026-12-01, pool-index order vs this, tests/run/c
/// and bench at -O1..-O3: nbody +4 B on m16 and m32 DOS,
/// x87_asm_value_live_across +2 B on m32 DOS, no cell smaller. The rest keep
/// their order.
pub fn gap_filled<'a>(
    entries: impl Iterator<Item = (&'a [u8], i64)>,
    at: i64,
) -> Vec<(&'a [u8], i64)> {
    let mut all = wide_first(entries);
    let wide = all.iter().take_while(|(bytes, _)| bytes.len() >= 8).count();
    if wide == 0 {
        return all;
    }
    let mut narrow = all.split_off(wide);
    let mut at = at;
    let mut filled = Vec::new();
    loop {
        let fits = [4_usize, 2, 1]
            .into_iter()
            .find_map(
                |size| {
                    let room = (8 - at % 8) % 8;
                    let one = (size as i64) <= room && at % size as i64 == 0;
                    one.then(|| narrow.iter().position(|(bytes, _)| bytes.len() == size)).flatten()
                },
            );
        let Some(found) = fits else { break };
        let one = narrow.remove(found);
        at += one.0.len() as i64;
        filled.push(one);
    }
    filled.into_iter().chain(all).chain(narrow).collect()
}

/// Whether `name` is a label assembly made for the pool: `$K` a constant, `$J`
/// a jump table.
pub fn is_pool(name: &str) -> bool {
    name.starts_with("$K") || name.starts_with("$J")
}

/// Constant `name` of `bytes` as `.data` lays it down. Every entry is aligned
/// to its size, as the pin's `emitConstantPool` aligns each to its type
/// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/AsmPrinter/AsmPrinter.cpp#L3383>):
/// a 486 takes 3 clocks more for a dword or double off its boundary (Intel486
/// data sheet 240440-002, section 10.1 and Table 2.1), and a 16-byte one is an
/// SSE operand, which must be aligned. An entry on its boundary still states
/// it: an offset is an address only where the segment starts as aligned. At
/// -Os it states it only where that is free (`dataorder::laid_down`): raising
/// the segment would cost the linked image the bytes before it.
pub fn entry(
    name: String,
    bytes: Vec<u8>,
    size: bool,
) -> crate::backend::dataorder::Item {
    let to = match bytes.len() {
        16.. => 16,
        8..16 => 8,
        4..8 => 4,
        2..4 => 2,
        _ => 1,
    };
    let mut datums = vec![Datum::Label(masm::Label { name }), Datum::Bytes(bytes)];
    if to > 1 && !size {
        datums.insert(0, Datum::Align(masm::Align { to }));
    }
    crate::backend::dataorder::Item { datums, comdat: None, zeros: false, if_free: to }
}

/// The x87 instruction that loads `value` with no memory operand, and whether
/// an `fchs` follows: +-0.0 and +-1.0, the ones gcc's
/// `standard_80387_constant_p` knows (i386.cc L5113-5153) and LLVM keeps legal
/// immediates (X86ISelLowering.cpp L777-780).
#[must_use]
pub fn x87_constant(value: f64) -> Option<(&'static str, bool)> {
    if value == 0.0 {
        Some(("fldz", value.is_sign_negative()))
    } else if value == 1.0 {
        Some(("fld1", false))
    } else if value == -1.0 {
        Some(("fld1", true))
    } else {
        None
    }
}

/// Whether storing `value` (`size` bytes) as `x87_constant` and an `fstp` beats
/// the integer stores. A float of 0.0 or -1.0 is one dword: it shares a zeroed
/// register (4 bytes, 3 at m32) or ties `fld1`, `fchs`, `fstp` (7), so only 1.0
/// and the doubles, two dwords, pay.
#[must_use]
pub fn x87_store_pays(
    value: f64,
    size: u64,
) -> bool {
    x87_constant(value).is_some() && (size == 8 || value == 1.0)
}

/// `value` in the narrowest float format that holds it exactly, as GCC's
/// `compress_float_constant`: its bytes.
#[must_use]
pub fn narrowest(value: f64) -> Vec<u8> {
    let single = value as f32;
    if f64::from(single) == value || value.is_nan() {
        single.to_le_bytes().to_vec()
    } else {
        value.to_le_bytes().to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::gap_filled;

    fn order(
        entries: &[(&[u8], i64)],
        at: i64,
    ) -> Vec<i64> {
        gap_filled(entries.iter().copied(), at).into_iter().map(|(_, id)| id).collect()
    }

    /// x_horner -Os m32: a dword global ends the data at 4 mod 8, the double
    /// pads 4 bytes and the float follows it; the float belongs in the pad.
    #[test]
    fn a_dword_fills_the_pad_before_a_double() {
        let (double, float) = ([0_u8; 8], [0_u8; 4]);
        assert_eq!(order(&[(&double, 8), (&float, 9)], 68), vec![9, 8]);
    }

    #[test]
    fn an_aligned_start_keeps_the_wide_first_order() {
        let (double, float) = ([0_u8; 8], [0_u8; 4]);
        assert_eq!(order(&[(&float, 9), (&double, 8)], 64), vec![8, 9]);
    }

    #[test]
    fn a_word_and_a_byte_fill_a_three_byte_gap_after_an_odd_start() {
        let (double, word, byte) = ([0_u8; 8], [0_u8; 2], [0_u8; 1]);
        assert_eq!(order(&[(&double, 1), (&byte, 2), (&word, 3)], 5), vec![2, 3, 1]);
    }
}
