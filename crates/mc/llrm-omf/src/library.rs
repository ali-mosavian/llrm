//! Reading an OMF library (`.LIB`): its modules.
//!
//! # How it works
//! A library is a header record, whose length is the page size, then modules,
//! each from its `THEADR` to its `MODEND` and beginning on a page, then the
//! dictionary, which is not read: the modules name their own symbols.

use crate::omf::{MODEND, THEADR, ValueError};

const HEADER: u8 = 0xF0;
/// `LHEADR`: the header of a module that names it for its library.
const LHEADR: u8 = 0x82;

/// Whether `bytes` begin as a library that [`modules`] reads.
pub fn is_library(bytes: &[u8]) -> bool {
    bytes.first() == Some(&HEADER)
}

/// The modules of the library `bytes`, each as the bytes of an object file.
pub fn modules(bytes: &[u8]) -> Result<Vec<&[u8]>, ValueError> {
    let end = |at: usize| match bytes.get(at + 1..at + 3) {
        Some(&[low, high]) => Ok(at + 3 + usize::from(u16::from_le_bytes([low, high]))),
        _ => Err(ValueError(format!("the library is cut short at {at:#x}"))),
    };
    if !is_library(bytes) {
        return Err(ValueError("not an OMF library".to_owned()));
    }
    let page = end(0)?;
    let (mut modules, mut start) = (Vec::new(), page);
    while matches!(bytes.get(start), Some(&(THEADR | LHEADR))) {
        let mut at = start;
        while bytes.get(at).is_some_and(|kind| kind & 0xFE != MODEND) {
            at = end(at)?;
        }
        let past = end(at)?;
        modules.push(bytes.get(start..past).ok_or_else(|| ValueError("a module past the end".to_owned()))?);
        start = past.next_multiple_of(page);
    }
    Ok(modules)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::omf::Record;

    #[test]
    fn a_librarys_modules_begin_on_its_pages() {
        let module = |name: &[u8]| {
            let header = [&[name.len() as u8], name].concat();
            [Record::new(THEADR, header).emit(), Record::new(MODEND, vec![0]).emit()].concat()
        };
        let (a, b) = (module(b"a.c"), module(b"a_longer_name.c"));
        let mut library = Record::new(HEADER, vec![0; 12]).emit();
        for one in [&a, &b] {
            library.extend(one);
            library.resize(library.len().next_multiple_of(16), 0);
        }
        library.push(0xF1);
        assert_eq!(modules(&library).expect("a library"), [&a[..], &b]);
        assert!(modules(&library[..40]).is_err());
        assert!(modules(&a).is_err());
    }
}
