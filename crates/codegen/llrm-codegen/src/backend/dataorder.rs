//! The default data segment laid down for the last time.
//!
//! # How it works
//! Items come in the order the module has them. Where size is preferred they go
//! widest first (`llrm_mir::image::size_first`), and each is raised to the
//! alignment it takes where that is free (`DataLayout::free_padding`) at the
//! offset it lands on. Assembly lays down an LLVM IR module's `.data`; the
//! driver lays a frontend's out again (`driver::data`), where the offsets are
//! only known.
//!
//! # Example
//! At -Os `short s = 1; float f = 2.5f;` stores `_f` first, on a dword offset
//! at no cost, then `_s`; in module order `_s` came first and `_f` sat at
//! offset 2, where aligning it to 4 is never free.
//!
//! ```text
//!   _f label byte      db 000h,000h,020h,040h
//!   _s label byte      db 001h,000h
//! ```
//!
//! # Used by
//! `assemble.rs` and `driver/data.rs`.

use std::ops::Range;

use llrm_mir::datalayout::{DataLayout, Placement};

use crate::backend::masm;

/// A datum of the segment: its comdat (the extent is where it lands), whether
/// it is a variable of zeros, which moves to `.data?` after this
/// (`zero_to_bss`), and the alignment it takes where that is free.
pub struct Item {
    pub datums: Vec<masm::Datum>,
    pub comdat: Option<(String, masm::Comdat)>,
    pub zeros: bool,
    pub if_free: i64,
}

impl Item {
    /// The alignment it states whatever it costs: its leading `align`.
    fn required(&self) -> i64 {
        match self.datums.first() {
            Some(&masm::Datum::Align(masm::Align { to })) => to,
            _ => 1,
        }
    }

    /// Where it goes at -Os: the widest it may take first.
    fn align(&self) -> u64 {
        self.required().max(self.if_free) as u64
    }
}

/// `items` laid down, and each comdat with the range its item took.
pub fn laid_down(
    items: Vec<Item>,
    size: bool,
) -> (Vec<masm::Datum>, Vec<((String, masm::Comdat), Range<usize>)>) {
    laid_down_from(items, size, 0)
}

/// `laid_down` after `from` bytes of the segment.
pub fn laid_down_from(
    mut items: Vec<Item>,
    size: bool,
    from: i64,
) -> (Vec<masm::Datum>, Vec<((String, masm::Comdat), Range<usize>)>) {
    if size {
        llrm_mir::image::size_first(&mut items, Item::align);
    }
    // The offset counts what stays: the variables of zeros that `zero_to_bss`
    // moves are not before what follows them.
    let segment = items.iter().filter(|one| !one.zeros).map(Item::required).max().unwrap_or(1);
    let (mut data, mut comdats, mut end) = (Vec::new(), Vec::new(), from);
    for one in items {
        let start = data.len();
        let (required, if_free) = (one.required(), one.if_free);
        let Item { mut datums, comdat, zeros, .. } = one;
        if size
            && !zeros
            && if_free > required
            && DataLayout::free_padding(Placement::At { offset: end, segment }, if_free)
        {
            if matches!(datums.first(), Some(masm::Datum::Align(_))) {
                datums.remove(0);
            }
            datums.insert(0, masm::Datum::Align(masm::Align { to: if_free }));
        }
        data.extend(datums);
        if !zeros {
            end += masm::data_size(&data[start..], end);
        }
        if let Some(comdat) = comdat {
            comdats.push((comdat, start..data.len()));
        }
    }
    (data, comdats)
}
