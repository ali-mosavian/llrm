//! The symbols an OMF module shows the other files of a link.

use std::rc::Rc;

use llrm_object::symbols::{State, Symbol};

use crate::body::Body;
use crate::omf::{COMENT, EXTDEF, Record, ValueError, comdats, names, public_definitions};

const COMDEF: u8 = 0xB0;
const LEXTDEF: u8 = 0xB4;
const LCOMDEF: u8 = 0xB8;
const CEXTDEF: u8 = 0xBC;
/// Pairs of a name and the one it stands for.
const ALIAS: u8 = 0xC6;
/// The comment classes that make an external weak, or lazy: neither brings in
/// a library's module.
const WEAK_EXTERNALS: [u8; 2] = [0xA8, 0xA9];
/// A `COMDEF`'s data type of a far variable: a count and an element's size.
const FAR: u8 = 0x61;

/// A `COMDEF`'s number: its first byte, or the width that byte stands for.
fn communal(body: &mut Body<'_>) -> Result<u64, ValueError> {
    match body.byte()? {
        small @ 0..=0x80 => Ok(u64::from(small)),
        0x81 => body.number(2),
        0x84 => body.number(3),
        0x88 => body.number(4),
        other => Err(ValueError(format!("{other:#x} begins no communal length"))),
    }
}

/// The externals of a module, in the order an index counts them: None is one
/// of the module's own.
fn externals(
    records: &[Rc<Record>],
    names: &[String],
) -> Result<Vec<Option<Symbol>>, ValueError> {
    let mut found = Vec::new();
    for record in records {
        let kind = record.r#type & 0xFE;
        let mut body = Body(&record.body);
        while matches!(kind, EXTDEF | COMDEF | LEXTDEF | LCOMDEF | CEXTDEF) && !body.is_empty() {
            let name = if kind == CEXTDEF { named(names, body.index()?)? } else { body.name()? };
            body.index()?;
            let state = if matches!(kind, COMDEF | LCOMDEF) {
                let far = body.byte()? == FAR;
                let size = communal(&mut body)?;
                State::Common { size: if far { size.saturating_mul(communal(&mut body)?) } else { size }, align: 1 }
            } else {
                State::Undefined { weak: false }
            };
            found.push((!matches!(kind, LEXTDEF | LCOMDEF)).then_some(Symbol::plain(name, state)));
        }
    }
    Ok(found)
}

fn named(
    names: &[String],
    index: usize,
) -> Result<String, ValueError> {
    names.get(index).cloned().ok_or_else(|| ValueError(format!("the module has no name {index}")))
}

/// The symbols `records` show the other files of a link. A module may name by
/// an external what it defines itself.
pub fn symbols(records: &[Rc<Record>]) -> Result<Vec<Symbol>, ValueError> {
    let names = names(records);
    let mut externals = externals(records, &names)?;
    let mut symbols: Vec<Symbol> = public_definitions(records)?
        .into_keys()
        .map(|name| Symbol::plain(name, State::Defined { weak: false }))
        .collect();
    let shown = comdats(records)?.into_iter().filter(|one| !one.local);
    symbols.extend(shown.map(|one| Symbol::plain(one.name, State::Defined { weak: one.selection != 0 })));
    for record in records {
        let mut body = Body(&record.body);
        if record.r#type == ALIAS {
            while !body.is_empty() {
                symbols.push(Symbol::plain(body.name()?, State::Defined { weak: false }));
                symbols.push(Symbol::plain(body.name()?, State::Undefined { weak: false }));
            }
        } else if record.r#type == COMENT {
            body.byte()?;
            if WEAK_EXTERNALS.contains(&body.byte()?) {
                while !body.is_empty() {
                    let weak = body.index()?;
                    body.index()?;
                    if let Some(Some(external)) = weak.checked_sub(1).and_then(|at| externals.get_mut(at)) {
                        external.state = State::Undefined { weak: true };
                    }
                }
            }
        }
    }
    symbols.extend(externals.into_iter().flatten());
    Ok(symbols)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::omf::{COMDAT, LLNAMES, LNAMES, PUBDEF};

    fn record(
        kind: u8,
        parts: &[&[u8]],
    ) -> Rc<Record> {
        Rc::new(Record::new(kind, parts.concat()))
    }

    /// An external counts whatever record it is in: `maybe` is the fifth, and
    /// the weak comment names it so. `data` is 3 far elements of 0x140 bytes.
    #[test]
    fn a_module_shows_what_it_defines_and_uses() {
        let records = [
            record(LNAMES, &[b"\x00\x04CODE"]),
            record(LLNAMES, &[b"\x04mine"]),
            record(LNAMES, &[b"\x04once\x04many\x05named"]),
            record(EXTDEF, &[b"\x04used\x00"]),
            record(COMDEF, &[b"\x04near\x00\x62\x08", b"\x04data\x00\x61\x03\x81\x40\x01"]),
            record(LEXTDEF, &[b"\x05local\x00"]),
            record(EXTDEF, &[b"\x05maybe\x00"]),
            record(CEXTDEF, &[b"\x06\x00"]),
            record(COMENT, &[b"\x80\xA8\x05\x01"]),
            record(PUBDEF, &[b"\x00\x01\x04main\x00\x00\x00"]),
            // Explicit allocations in segment 1; one continued, one local.
            record(COMDAT[0], &[b"\x00\x00\x00\x00\x00\x00\x00\x01\x04\x90"]),
            record(COMDAT[0], &[b"\x01\x00\x00\x01\x00\x00\x00\x01\x04\x90"]),
            record(COMDAT[1], &[b"\x00\x11\x00\x00\x00\x00\x00\x00\x05\x90"]),
            record(COMDAT[0], &[b"\x04\x00\x00\x00\x00\x00\x00\x01\x03\x90"]),
        ];
        let found: Vec<_> = symbols(&records).expect("symbols").into_iter().map(|one| (one.name, one.state)).collect();
        let (defined, undefined) = (|weak| State::Defined { weak }, |weak| State::Undefined { weak });
        let expected = [
            ("main", defined(false)),
            ("once", defined(false)),
            ("many", defined(true)),
            ("used", undefined(false)),
            ("near", State::Common { size: 8, align: 1 }),
            ("data", State::Common { size: 0x3C0, align: 1 }),
            ("maybe", undefined(true)),
            ("named", undefined(false)),
        ];
        assert_eq!(found, expected.map(|(name, state)| (name.to_owned(), state)));
    }

    /// A damaged object stopped the compiler: a PUBDEF with no body
    /// (`90 01 00 6F`) was read past its end. Any prefix of any record is an
    /// answer or an error.
    #[test]
    fn a_record_cut_short_is_an_error() {
        let empty = crate::omf::parse(b"\x90\x01\x00\x6F").expect("a record");
        assert!(symbols(&empty).is_err());
        let whole = b"\x81\x90\x00\x00\x00\x81\x01\x05\xFF\x00\x88\x02";
        for kind in 0..=u8::MAX {
            for end in 0..=whole.len() {
                for start in 0..=end {
                    let _ = symbols(&[record(kind, &[&whole[start..end]])]);
                }
            }
        }
    }

    /// Watcom's library defines `__pgmptr` so: a unit's own definition of it
    /// went unseen beside the library's.
    #[test]
    fn an_alias_is_defined_and_uses_what_it_stands_for() {
        let found = symbols(&[record(ALIAS, &[b"\x08__pgmptr\x0b__LpPgmName"])]).expect("symbols");
        let expected = [
            Symbol::plain("__pgmptr".to_owned(), State::Defined { weak: false }),
            Symbol::plain("__LpPgmName".to_owned(), State::Undefined { weak: false }),
        ];
        assert_eq!(found, expected);
    }
}
