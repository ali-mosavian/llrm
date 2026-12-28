//! The IR an object carries to the link (`Role::Ir`): `COMENT` records of a
//! class of llrm's own, which a linker that does not know it passes over.
//!
//! # How it works
//! A record holds under a kilobyte, so the IR is cut into parts. Each is the
//! class, [`SIGNATURE`], the part's number and how many there are (32 bits
//! each), and its bytes; [`read`] refuses a part that is missing or out of
//! order.
//!
//! OMF leaves the classes from 0xC0 to the user. Open Watcom takes 0xFD to
//! 0xFF of those, and Turbo Debugger 0xE0 to 0xEF.

use std::rc::Rc;

use crate::omf::{COMENT, Record, ValueError};

const CLASS: u8 = 0xD1;
const SIGNATURE: &[u8] = b"llrm-ir\0";
/// `NOPURGE | NOLIST`: a librarian keeps the record.
const ATTRIBUTES: u8 = 0xC0;
/// The bytes of IR in a record: with its header it stays under the 1,024 that
/// Microsoft's LINK reads.
const PART: usize = 960;

pub(crate) fn records(ir: &[u8]) -> Vec<Rc<Record>> {
    let parts = ir.len().div_ceil(PART) as u32;
    ir.chunks(PART)
        .zip(0_u32..)
        .map(|(part, number)| {
            let header = [&[ATTRIBUTES, CLASS][..], SIGNATURE, &number.to_le_bytes(), &parts.to_le_bytes()].concat();
            Rc::new(Record::new(COMENT, [&header, part].concat()))
        })
        .collect()
}

/// The IR `records` carry, if they do.
pub fn read(records: &[Rc<Record>]) -> Result<Option<Vec<u8>>, ValueError> {
    let mut ir = Vec::new();
    let (mut read, mut expected) = (0, None);
    let parts = records
        .iter()
        .filter(|one| one.r#type & 0xFE == COMENT)
        .filter_map(
            |one| match &one.body[..] {
                [_, CLASS, rest @ ..] => rest.strip_prefix(SIGNATURE),
                _ => None,
            },
        );
    for part in parts {
        let Some((header, bytes)) = part.split_first_chunk::<8>() else {
            return Err(ValueError("a part of the object's IR is cut short".to_owned()));
        };
        let word = |at: usize| u32::from_le_bytes(header[at..at + 4].try_into().expect("four bytes"));
        if word(0) != read || expected.is_some_and(|all| all != word(4)) {
            return Err(ValueError(format!("part {} of the object's IR is not where part {read} belongs", word(0))));
        }
        (read, expected) = (read + 1, Some(word(4)));
        ir.extend(bytes);
    }
    match expected {
        None => Ok(None),
        Some(all) if all == read => Ok(Some(ir)),
        Some(all) => Err(ValueError(format!("{read} of the {all} parts of the object's IR"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_ir_is_read_back_and_a_lost_part_is_refused() {
        let ir: Vec<u8> = (0..5000_u32).map(|one| one as u8).collect();
        let mut all = records(&ir);
        assert!(all.iter().all(|one| one.emit().len() <= 1024) && all.len() > 1);
        assert_eq!(read(&all).unwrap(), Some(ir));
        let last = all.pop();
        assert!(read(&all).is_err());
        all.remove(0);
        all.extend(last);
        assert!(read(&all).is_err());
        assert_eq!(read(&[]).unwrap(), None);
    }
}
