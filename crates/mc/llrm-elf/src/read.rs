//! Reading an ELF file: its sections by name, and the symbols it shows a link.

use std::borrow::Cow;

use llrm_object::Visibility;
use llrm_object::symbols::{State, Symbol};

use crate::{SHT_NOBITS, SHT_SYMTAB, STB_LOCAL, STB_WEAK};

const ET_DYN: usize = 3;
const SHT_DYNSYM: u32 = 11;
const SHN_UNDEF: usize = 0;
const SHN_COMMON: usize = 0xFFF2;
/// x86-64's common symbols past the small code model.
const SHN_X86_64_LCOMMON: usize = 0xFF02;

/// Why bytes are not an ELF file this reader takes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Damaged(pub String);

/// The sections of an ELF file of either class and byte order.
pub struct File<'a> {
    fields: Fields<'a>,
    /// In the file's order, the null section first.
    sections: Vec<Section<'a>>,
}

struct Section<'a> {
    name: &'a [u8],
    kind: usize,
    /// `sh_link`: a symbol table's strings.
    link: usize,
    contents: &'a [u8],
}

/// The fields of a file of one class and byte order.
#[derive(Clone, Copy)]
struct Fields<'a> {
    bytes: &'a [u8],
    wide: bool,
    big_endian: bool,
}

impl<'a> Fields<'a> {
    fn number(
        &self,
        at: usize,
        width: usize,
    ) -> Result<usize, Damaged> {
        let field = self.slice(at, width)?;
        let digits: &mut dyn Iterator<Item = &u8> =
            if self.big_endian { &mut field.iter() } else { &mut field.iter().rev() };
        let value = digits.fold(0_u64, |value, &digit| value << 8 | u64::from(digit));
        usize::try_from(value).map_err(|_| Damaged(format!("{value:#x} at {at:#x} is past any file")))
    }

    /// The address-sized field at `narrow` in a 32-bit file, at `wide` in a
    /// 64-bit one.
    fn word(
        &self,
        narrow: usize,
        wide: usize,
    ) -> Result<usize, Damaged> {
        if self.wide { self.number(wide, 8) } else { self.number(narrow, 4) }
    }

    fn slice(
        &self,
        at: usize,
        size: usize,
    ) -> Result<&'a [u8], Damaged> {
        at.checked_add(size)
            .and_then(|end| self.bytes.get(at..end))
            .ok_or_else(|| Damaged(format!("{size} bytes at {at:#x} are past the end")))
    }
}

impl<'a> File<'a> {
    pub fn read(bytes: &'a [u8]) -> Result<Self, Damaged> {
        let [0x7F, b'E', b'L', b'F', class @ (1 | 2), order @ (1 | 2), ..] = *bytes else {
            return Err(Damaged("not an ELF file".to_owned()));
        };
        let fields = Fields { bytes, wide: class == 2, big_endian: order == 2 };
        let table = fields.word(0x20, 0x28)?;
        let [entry, count, names] =
            if fields.wide { [0x3A, 0x3C, 0x3E] } else { [0x2E, 0x30, 0x32] }.map(|at| fields.number(at, 2));
        let (entry, names) = (entry?, names?);
        let header = |index: usize| {
            let at = index
                .checked_mul(entry)
                .and_then(|past| table.checked_add(past))
                .ok_or_else(|| Damaged("a section table past the end".to_owned()))?;
            fields.slice(at, if fields.wide { 64 } else { 40 }).map(|_| at)
        };
        let contents = |at: usize| {
            if fields.number(at + 4, 4)? == SHT_NOBITS as usize {
                return Ok(&[][..]);
            }
            fields.slice(fields.word(at + 0x10, at + 0x18)?, fields.word(at + 0x14, at + 0x20)?)
        };
        // The null section holds the count where it is past the field.
        let count = match count? {
            0 if table != 0 => fields.word(table + 0x14, table + 0x20)?,
            count => count,
        };
        let mut sections = Vec::new();
        if count > 0 {
            let strings = contents(header(names)?)?;
            for index in 0..count {
                let at = header(index)?;
                sections.push(Section {
                    name: string(strings, fields.number(at, 4)?)?,
                    kind: fields.number(at + 4, 4)?,
                    link: fields.number(at + if fields.wide { 0x28 } else { 0x18 }, 4)?,
                    contents: if index == 0 { &[] } else { contents(at)? },
                });
            }
        }
        Ok(Self { fields, sections })
    }

    /// Every section's name and contents, in the file's order.
    pub fn sections(&self) -> impl Iterator<Item = (Cow<'a, str>, &'a [u8])> + '_ {
        self.sections.iter().map(|one| (String::from_utf8_lossy(one.name), one.contents))
    }

    /// The contents of the first section `name`.
    pub fn section(
        &self,
        name: &str,
    ) -> Option<&'a [u8]> {
        self.sections.iter().find(|one| one.name == name.as_bytes()).map(|one| one.contents)
    }

    /// A shared library, not an object.
    pub fn is_shared(&self) -> Result<bool, Damaged> {
        Ok(self.fields.number(0x10, 2)? == ET_DYN)
    }

    /// The symbols the file shows the other files of a link: a shared
    /// library's are its dynamic ones.
    pub fn symbols(&self) -> Result<Vec<Symbol>, Damaged> {
        let kind = if self.is_shared()? { SHT_DYNSYM } else { SHT_SYMTAB } as usize;
        let mut symbols = Vec::new();
        for table in self.sections.iter().filter(|one| one.kind == kind) {
            let strings = self.sections.get(table.link).ok_or_else(|| Damaged("symbols without names".to_owned()))?;
            let fields = Fields { bytes: table.contents, ..self.fields };
            let (entry, info, other, section) = if fields.wide { (24, 4, 5, 6) } else { (16, 12, 13, 14) };
            // The first is the null symbol.
            for at in (0..table.contents.len()).step_by(entry).skip(1) {
                let binding = fields.number(at + info, 1)? as u8 >> 4;
                if binding == STB_LOCAL {
                    continue;
                }
                let weak = binding == STB_WEAK;
                let state = match fields.number(at + section, 2)? {
                    SHN_UNDEF => State::Undefined { weak },
                    SHN_COMMON | SHN_X86_64_LCOMMON => State::Common {
                        size: fields.word(at + 8, at + 16)? as u64,
                        align: fields.word(at + 4, at + 8)? as u64,
                    },
                    _ => State::Defined { weak },
                };
                let name = String::from_utf8_lossy(string(strings.contents, fields.number(at, 4)?)?).into_owned();
                let visibility = match fields.number(at + other, 1)? & 3 {
                    0 => Visibility::Default,
                    3 => Visibility::Protected,
                    _ => Visibility::Hidden,
                };
                symbols.push(Symbol { name, state, visibility });
            }
        }
        Ok(symbols)
    }
}

/// The NUL-terminated name at `at` of a string table.
fn string(
    strings: &[u8],
    at: usize,
) -> Result<&[u8], Damaged> {
    let rest = strings.get(at..).ok_or_else(|| Damaged(format!("a name at {at:#x}, past the string table")))?;
    Ok(rest.split(|&one| one == 0).next().unwrap_or_default())
}
