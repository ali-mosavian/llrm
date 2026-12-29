//! Reading a record's body field by field: one cut short is an error.

use crate::omf::ValueError;

/// What is left of a record's body.
pub(crate) struct Body<'a>(pub(crate) &'a [u8]);

impl<'a> Body<'a> {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn bytes(
        &mut self,
        count: usize,
    ) -> Result<&'a [u8], ValueError> {
        let (taken, rest) =
            self.0.split_at_checked(count).ok_or_else(|| ValueError("a record is cut short".to_owned()))?;
        self.0 = rest;
        Ok(taken)
    }

    pub(crate) fn byte(&mut self) -> Result<u8, ValueError> {
        Ok(self.bytes(1)?[0])
    }

    /// One byte under 128, otherwise two with the top bit set.
    pub(crate) fn index(&mut self) -> Result<usize, ValueError> {
        let first = usize::from(self.byte()?);
        Ok(if first & 0x80 == 0 { first } else { (first & 0x7F) << 8 | usize::from(self.byte()?) })
    }

    pub(crate) fn name(&mut self) -> Result<String, ValueError> {
        let count = self.byte()?;
        Ok(self.bytes(usize::from(count))?.iter().map(|&one| char::from(one)).collect())
    }

    /// The little-endian number in the next `width` bytes.
    pub(crate) fn number(
        &mut self,
        width: usize,
    ) -> Result<u64, ValueError> {
        Ok(self.bytes(width)?.iter().rev().fold(0, |sum, &one| sum << 8 | u64::from(one)))
    }

    /// A segment by its index; an absolute one, 0, has its frame after it.
    pub(crate) fn segment(&mut self) -> Result<usize, ValueError> {
        let segment = self.index()?;
        if segment == 0 {
            self.bytes(2)?;
        }
        Ok(segment)
    }
}
