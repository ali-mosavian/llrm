//! Reading an ELF object: its sections by name.

/// Why bytes are not an ELF file this reader takes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Damaged(pub String);

/// The sections of an ELF file of either class and byte order.
pub struct File<'a> {
    /// Each section's name and contents, in the file's order.
    sections: Vec<(&'a [u8], &'a [u8])>,
}

/// The fields of a file of one class and byte order.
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
        // Its name, and the bytes the file has of it.
        let header = |index: usize| -> Result<(usize, &'a [u8]), Damaged> {
            let at = index
                .checked_mul(entry)
                .and_then(|past| table.checked_add(past))
                .ok_or_else(|| Damaged("a section table past the end".to_owned()))?;
            fields.slice(at, if fields.wide { 64 } else { 40 })?;
            let stored = fields.number(at + 4, 4)? != crate::SHT_NOBITS as usize;
            let (offset, size) = (fields.word(at + 0x10, at + 0x18)?, fields.word(at + 0x14, at + 0x20)?);
            Ok((fields.number(at, 4)?, if stored { fields.slice(offset, size)? } else { &[] }))
        };
        // The first, null, section holds the count where it is past the field.
        let count = match count? {
            0 if table != 0 => fields.word(table + 0x14, table + 0x20)?,
            count => count,
        };
        let mut sections = Vec::new();
        if count > 0 {
            let strings = header(names)?.1;
            for index in 1..count {
                let (name, contents) = header(index)?;
                let name = strings.get(name..).and_then(|rest| rest.split(|&one| one == 0).next());
                let name = name.ok_or_else(|| Damaged(format!("section {index} has no name")))?;
                sections.push((name, contents));
            }
        }
        Ok(Self { sections })
    }

    /// The contents of the first section `name`.
    pub fn section(
        &self,
        name: &str,
    ) -> Option<&'a [u8]> {
        self.sections.iter().find(|(one, _)| *one == name.as_bytes()).map(|(_, contents)| *contents)
    }
}
