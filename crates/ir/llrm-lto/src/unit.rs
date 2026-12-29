//! One module as an object carries it to the link: its IR, and what the
//! compile was told that the IR does not say.
//!
//! # How it works
//! A unit is a magic line and then fields, each `NAME LENGTH`, a newline,
//! LENGTH bytes and a newline. The build that wrote it is the first field:
//! another build's IR may mean something else, so [`Unit::read`] refuses it
//! ([`Refusal::OtherBuild`]) before it reads the rest. The module is MIR's
//! text. The use-list orders are left out, as the pin's `EmbedBitcodePass`
//! leaves them
//! ([EmbedBitcodePass.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/EmbedBitcodePass.cpp)).
//!
//! No field names a source language: a module of any front end is a unit once
//! its symbols are spelled as its object spells them.
//!
//! # Example
//! ```text
//! llrm-lto-unit
//! build 7
//! c479fb8
//! triple 24
//! x86_64-unknown-linux-gnu
//! option 3
//! -O2
//! module 38
//! define i32 @one() {
//!   ret i32 1
//! }
//! ```

use llrm_mir::{Module, parse, print};

const MAGIC: &[u8] = b"llrm-lto-unit\n";

pub struct Unit {
    /// The module's `target triple`, which MIR does not keep.
    pub triple: Option<String>,
    /// The backend's options, as its command line had them.
    pub options: Vec<String>,
    pub module: Module,
}

/// Why bytes are not a unit this build can use.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Not a unit at all.
    NotAUnit,
    /// A unit of the build named: its object's machine code is still good.
    OtherBuild(String),
    /// A unit of this build that does not read back, and why.
    Damaged(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::NotAUnit => out.write_str("not an LTO unit"),
            Self::OtherBuild(build) => write!(out, "an LTO unit of another compiler build ({build})"),
            Self::Damaged(why) => write!(out, "a damaged LTO unit: {why}"),
        }
    }
}

impl Unit {
    /// The unit as `build` writes it.
    pub fn write(
        &self,
        build: &str,
    ) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        let mut field = |name: &str, value: &str| {
            out.extend_from_slice(format!("{name} {}\n", value.len()).as_bytes());
            out.extend_from_slice(value.as_bytes());
            out.push(b'\n');
        };
        field("build", build);
        if let Some(triple) = &self.triple {
            field("triple", triple);
        }
        self.options.iter().for_each(|one| field("option", one));
        field("module", &print::module(&self.module));
        out
    }

    /// The unit in `bytes`, if `build` wrote it.
    pub fn read(
        bytes: &[u8],
        build: &str,
    ) -> Result<Self, Refusal> {
        let mut rest = bytes.strip_prefix(MAGIC).ok_or(Refusal::NotAUnit)?;
        match field(&mut rest)? {
            ("build", wrote) if wrote == build => {}
            ("build", wrote) => return Err(Refusal::OtherBuild(wrote.to_owned())),
            (name, _) => return Err(Refusal::Damaged(format!("it begins with `{name}`"))),
        }
        let (mut triple, mut options) = (None, Vec::new());
        loop {
            match field(&mut rest)? {
                ("triple", value) => triple = Some(value.to_owned()),
                ("option", value) => options.push(value.to_owned()),
                ("module", text) => {
                    let module = parse::module(text).map_err(|error| Refusal::Damaged(error.to_string()))?;
                    return Ok(Self { triple, options, module });
                }
                (name, _) => return Err(Refusal::Damaged(format!("an unknown field `{name}`"))),
            }
        }
    }
}

/// The next field of `rest`, its name and its value.
fn field<'a>(rest: &mut &'a [u8]) -> Result<(&'a str, &'a str), Refusal> {
    let cut = || Refusal::Damaged("it is cut short".to_owned());
    let text = |bytes: &'a [u8]| std::str::from_utf8(bytes).map_err(|error| Refusal::Damaged(error.to_string()));
    let end = rest.iter().position(|&one| one == b'\n').ok_or_else(cut)?;
    let head = text(&rest[..end])?;
    let (name, length) = head
        .split_once(' ')
        .and_then(|(name, length)| Some((name, length.parse::<usize>().ok()?)))
        .ok_or_else(|| Refusal::Damaged(format!("`{head}` is no field")))?;
    let body = &rest[end + 1..];
    let value = body.get(..length).filter(|_| body.get(length) == Some(&b'\n')).ok_or_else(cut)?;
    *rest = &body[length + 1..];
    Ok((name, text(value)?))
}

#[cfg(test)]
#[path = "unit_tests.rs"]
mod tests;
