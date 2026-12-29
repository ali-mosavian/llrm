//! Which definition of each symbol a link takes, and which of the units'
//! definitions something outside them may use.
//!
//! # How it works
//! The rules are lld's: `Symbol::resolve`
//! ([Symbols.cpp#L423](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/lld/ELF/Symbols.cpp#L423))
//! for the definition, `BitcodeCompiler::add`
//! ([LTO.cpp#L239](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/lld/ELF/LTO.cpp#L239))
//! and `LTO::addModuleToGlobalRes`
//! ([LTO.cpp#L717](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/LTO/LTO.cpp#L717))
//! for its uses.
//! - Files join in order. A library's member joins when a file uses a symbol it
//!   defines, and not for a weak use.
//! - A strong definition replaces a common symbol, which replaces a weak
//!   definition; of two alike the first is taken, and of two commons the
//!   larger.
//! - A definition is preserved if a file that is no unit names it, if the link
//!   itself asks for it, if the code generator or the optimizer may call it, if
//!   `llvm.used` or `llvm.compiler.used` holds it, or if its section is reached
//!   through `__start_` or `__stop_`.
//!
//! # Example
//! `main.o` (a unit) defines `main` and `twice`; `crt1.o` uses `main`. Both
//! definitions are taken, and `main` alone is preserved.

use std::collections::{BTreeMap, BTreeSet};

use llrm_analysis::globalsaa::held_by;
use llrm_mir::module::Module;
use llrm_object::symbols::{State, Symbol};
use llrm_support::hash::HashMap;

/// What a file holds, as far as the link can see into it.
enum Holds<'a> {
    Unit(&'a Module),
    Machine,
    Shared,
}

/// A file of the link.
pub struct File<'a> {
    holds: Holds<'a>,
    symbols: Vec<Symbol>,
    /// A library's: it joins the link only when it is wanted.
    member: bool,
}

impl<'a> File<'a> {
    /// An object whose IR the link compiles.
    pub fn unit(
        module: &'a Module,
        member: bool,
    ) -> Result<Self, String> {
        Ok(Self { holds: Holds::Unit(module), symbols: crate::symbols::symbols(module)?, member })
    }

    /// An object the link takes as machine code.
    pub fn object(
        symbols: Vec<Symbol>,
        member: bool,
    ) -> Self {
        Self { holds: Holds::Machine, symbols, member }
    }

    /// A shared library.
    pub fn shared(symbols: Vec<Symbol>) -> Self {
        Self { holds: Holds::Shared, symbols, member: false }
    }

    fn is_unit(&self) -> bool {
        matches!(self.holds, Holds::Unit(_))
    }
}

/// What the link is asked for, besides its files.
#[derive(Clone, Copy, Debug)]
pub struct Wanted<'a> {
    /// The entry point, and what the command line names (`-u`).
    pub roots: &'a [String],
    /// The routines the code generator calls (`getRuntimeLibcallSymbols`).
    pub runtime: &'a BTreeSet<String>,
    /// The functions the optimizer knows by name, and may make calls of
    /// (`TargetLibraryInfo`).
    pub library: &'a BTreeSet<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Resolution {
    /// Whether each file is part of the link.
    pub joined: Vec<bool>,
    /// The unit whose definition is taken, by symbol.
    pub units: BTreeMap<String, usize>,
    /// The names of `units` that must stay visible.
    pub preserved: BTreeSet<String>,
    /// The size and alignment of each common symbol of `units`.
    pub commons: BTreeMap<String, (u64, u64)>,
}

/// Two files, by their place in the link, define one symbol, and at least one
/// is a unit. Two that are not are the linker's to refuse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Duplicate {
    pub name: String,
    pub files: [usize; 2],
}

/// The link of `files`, in their order.
pub fn resolve(
    files: &[File<'_>],
    wanted: Wanted<'_>,
) -> Result<Resolution, Duplicate> {
    let mut link = Link { files, joined: vec![false; files.len()], names: HashMap::default(), duplicate: None };
    for (at, file) in files.iter().enumerate() {
        if file.member { link.offer(at) } else { link.join(at) }
    }
    for name in wanted.roots {
        link.name(name).outside = true;
        link.refer(name, false);
    }
    // Any other the final link finds, once the units are machine code.
    if files.iter().zip(&link.joined).any(|(file, joined)| *joined && file.is_unit()) {
        for name in wanted.runtime {
            if let Some(Name { state: Taken::Offered { by, .. }, .. }) = link.names.get(name.as_str())
                && files[*by].is_unit()
            {
                link.join(*by);
            }
        }
    }
    match link.duplicate.take() {
        Some(duplicate) => Err(duplicate),
        None => Ok(link.resolution(wanted)),
    }
}

/// What the link has of a symbol so far.
#[derive(Clone, Copy, Debug, Default)]
enum Taken {
    #[default]
    Nothing,
    Undefined {
        weak: bool,
    },
    /// A member that has not joined defines it.
    Offered {
        by: usize,
        weak: bool,
    },
    Shared,
    Common {
        by: usize,
        size: u64,
        align: u64,
    },
    Defined {
        by: usize,
        weak: bool,
    },
}

#[derive(Default)]
struct Name {
    state: Taken,
    /// A file that is no unit names it, or the link itself.
    outside: bool,
    /// The largest size and alignment of the units' commons.
    common: Option<(u64, u64)>,
}

struct Link<'a> {
    files: &'a [File<'a>],
    joined: Vec<bool>,
    names: HashMap<&'a str, Name>,
    /// The first found.
    duplicate: Option<Duplicate>,
}

impl<'a> Link<'a> {
    fn name(
        &mut self,
        name: &'a str,
    ) -> &mut Name {
        self.names.entry(name).or_default()
    }

    /// The member `at` can join for what it defines (`Symbol::resolve` of a
    /// `LazySymbol`).
    fn offer(
        &mut self,
        at: usize,
    ) {
        let files = self.files;
        for symbol in files[at].symbols.iter().filter(|one| !one.state.is_undefined()) {
            let name = self.name(&symbol.name);
            match name.state {
                Taken::Nothing => name.state = Taken::Offered { by: at, weak: false },
                Taken::Undefined { weak: true } => name.state = Taken::Offered { by: at, weak: true },
                Taken::Undefined { weak: false } => return self.join(at),
                _ => {}
            }
        }
    }

    /// The file `at` is part of the link: its definitions first, so that what
    /// it defines itself brings in no member.
    fn join(
        &mut self,
        at: usize,
    ) {
        if std::mem::replace(&mut self.joined[at], true) {
            return;
        }
        let files = self.files;
        let file = &files[at];
        for symbol in &file.symbols {
            if !file.is_unit() {
                self.name(&symbol.name).outside = true;
            }
            match symbol.state {
                State::Undefined { .. } => {}
                _ if matches!(file.holds, Holds::Shared) => self.share(&symbol.name),
                State::Defined { weak } => self.define(&symbol.name, at, weak),
                State::Common { size, align } => self.common(&symbol.name, at, size, align),
            }
        }
        for symbol in &file.symbols {
            if let State::Undefined { weak } = symbol.state {
                self.refer(&symbol.name, weak);
            }
        }
    }

    fn refer(
        &mut self,
        symbol: &'a str,
        weak: bool,
    ) {
        let name = self.name(symbol);
        match &mut name.state {
            Taken::Nothing => name.state = Taken::Undefined { weak },
            Taken::Undefined { weak: all } => *all &= weak,
            Taken::Offered { weak: all, .. } if weak => *all = true,
            Taken::Offered { by, .. } => {
                let by = *by;
                self.join(by);
            }
            Taken::Shared | Taken::Common { .. } | Taken::Defined { .. } => {}
        }
    }

    fn share(
        &mut self,
        symbol: &'a str,
    ) {
        let name = self.name(symbol);
        if matches!(
            name.state,
            Taken::Nothing | Taken::Undefined { .. } | Taken::Offered { .. }
        ) {
            name.state = Taken::Shared;
        }
    }

    fn define(
        &mut self,
        symbol: &'a str,
        at: usize,
        weak: bool,
    ) {
        let files = self.files;
        let name = self.name(symbol);
        let replaces = match name.state {
            Taken::Defined { by, weak: false } if !weak => {
                if files[by].is_unit() || files[at].is_unit() {
                    let duplicate = Duplicate { name: symbol.to_owned(), files: [by, at] };
                    self.duplicate.get_or_insert(duplicate);
                }
                return;
            }
            Taken::Defined { weak: old, .. } => old && !weak,
            Taken::Common { .. } => !weak,
            _ => true,
        };
        if replaces {
            name.state = Taken::Defined { by: at, weak };
        }
    }

    fn common(
        &mut self,
        symbol: &'a str,
        at: usize,
        size: u64,
        align: u64,
    ) {
        let unit = self.files[at].is_unit();
        let name = self.name(symbol);
        if unit {
            let (most, widest) = name.common.unwrap_or_default();
            name.common = Some((most.max(size), widest.max(align)));
        }
        name.state = match name.state {
            Taken::Defined { weak: false, .. } => return,
            Taken::Common { by, size: old, align: other } => {
                Taken::Common { by: if old < size { at } else { by }, size: old.max(size), align: other.max(align) }
            }
            _ => Taken::Common { by: at, size, align },
        };
    }

    fn resolution(
        self,
        wanted: Wanted<'_>,
    ) -> Resolution {
        let units: Vec<(usize, &Module)> = (0..)
            .zip(self.files)
            .filter(|(at, _)| self.joined[*at])
            .filter_map(|(at, file)| if let Holds::Unit(module) = file.holds { Some((at, module)) } else { None })
            .collect();
        let used: BTreeSet<&str> = units
            .iter()
            .flat_map(|(_, module)| {
                let used = held_by(module, &["llvm.used", "llvm.compiler.used"]);
                used.into_iter().filter_map(|id| module.global(id).name.as_deref())
            })
            .collect();
        let in_reached_section = |symbol: &str| {
            units.iter().filter_map(|(_, module)| module.sections.get(symbol)).any(|section| {
                ["__start_", "__stop_"].iter().any(|end| self.names.contains_key(format!("{end}{section}").as_str()))
            })
        };
        let mut found = Resolution { joined: self.joined.clone(), ..Resolution::default() };
        for (&symbol, name) in &self.names {
            let by = match name.state {
                Taken::Defined { by, .. } => by,
                Taken::Common { by, .. } => by,
                _ => continue,
            };
            if !self.files[by].is_unit() {
                continue;
            }
            found.units.insert(symbol.to_owned(), by);
            if let (Taken::Common { .. }, Some(common)) = (name.state, name.common) {
                found.commons.insert(symbol.to_owned(), common);
            }
            if name.outside
                || used.contains(symbol)
                || wanted.runtime.contains(symbol)
                || wanted.library.contains(symbol)
                || in_reached_section(symbol)
            {
                found.preserved.insert(symbol.to_owned());
            }
        }
        found
    }
}

#[cfg(test)]
#[path = "resolve_tests.rs"]
mod tests;
