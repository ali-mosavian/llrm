//! A function's 6502 code as typed lines: labels and instructions with an
//! opcode and an addressing form, in place of printed text.
//!
//! # How it works
//! The emitter writes into an [`Asm`] as it did into a `String` (`writeln!`,
//! `push_str`); each finished line is parsed into a [`Line`] once. The passes
//! of [`crate::peephole`] and [`crate::relax`] then ask an [`Inst`] what it
//! does to the registers and flags ([`Op::flags`]), how many bytes it takes
//! ([`Inst::bytes`]) and where it branches, and never look at a mnemonic's
//! spelling. [`Asm`] prints back the text it was given.
//!
//! A line that is not an instruction of the table below nor a label is kept as
//! [`Line::Raw`]: the passes treat it as a barrier and size it as three bytes.
//!
//! # Example
//! ```text
//!   "  sta rc5\n  lda (rc2),y\n"  ->  [Inst(Sta, Direct "rc5"), Inst(Lda, IndirectY "rc2")]
//! ```

use std::fmt;
use std::hash::BuildHasher;

use llrm_support::hash::{FxBuild, HashMap};

macro_rules! opcodes {
    ($($variant:ident $name:literal),* $(,)?) => {
        /// The 6502 and 65C02 opcodes the emitter prints.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Op { $($variant),* }

        impl Op {
            /// The opcode spelled `name`, `None` for one not in the table.
            pub fn parse(name: &str) -> Option<Op> {
                match name { $($name => Some(Op::$variant),)* _ => None }
            }

            /// The mnemonic.
            pub fn name(self) -> &'static str {
                match self { $(Op::$variant => $name),* }
            }
        }
    };
}

opcodes! {
    Adc "adc", And "and", Asl "asl", Bcc "bcc", Bcs "bcs", Beq "beq", Bit "bit", Bmi "bmi", Bne "bne", Bpl "bpl",
    Bra "bra", Bvc "bvc", Bvs "bvs", Clc "clc", Cld "cld", Clv "clv", Cmp "cmp", Cpx "cpx", Cpy "cpy", Dec "dec",
    Dex "dex", Dey "dey", Eor "eor", Inc "inc", Inx "inx", Iny "iny", Jmp "jmp", Jsr "jsr", Lda "lda", Ldx "ldx",
    Ldy "ldy", Lsr "lsr", Nop "nop", Ora "ora", Pha "pha", Php "php", Phx "phx", Phy "phy", Pla "pla", Plp "plp",
    Plx "plx", Ply "ply", Rol "rol", Ror "ror", Rts "rts", Sbc "sbc", Sec "sec", Sed "sed", Sei "sei", Sta "sta",
    Stx "stx", Sty "sty", Stz "stz", Tax "tax", Tay "tay", Tsx "tsx", Txa "txa", Txs "txs", Tya "tya",
}

/// A set of the registers `a`, `x`, `y`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Registers(u8);

impl Registers {
    pub const A: Registers = Registers(1);
    pub const X: Registers = Registers(2);
    pub const Y: Registers = Registers(4);

    pub fn contains(
        self,
        other: Registers,
    ) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for Registers {
    type Output = Registers;

    fn bitor(
        self,
        other: Registers,
    ) -> Registers {
        Registers(self.0 | other.0)
    }
}

/// What an instruction does to the accumulator and the zero and sign flags.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flags {
    /// Neither `a` nor the flags change: a store, a carry flag, `pha`, `nop`.
    Keeps,
    /// The flags describe what these registers hold afterwards (a transfer
    /// leaves both).
    Of(Registers),
    /// The flags are set from some other result, or clobbered (a call).
    Sets,
    /// A branch, a jump or an instruction that may read the flags.
    Reads,
}

impl Op {
    /// What the opcode does to the zero and sign flags.
    pub fn flags(
        self,
        operand: &Operand,
    ) -> Flags {
        use Op::*;
        match self {
            Sta | Stx | Sty | Stz | Clc | Sec | Pha | Nop => Flags::Keeps,
            Lda | Pla | And | Ora | Eor | Adc | Sbc => Flags::Of(Registers::A),
            Txa => Flags::Of(Registers::A | Registers::X),
            Tya => Flags::Of(Registers::A | Registers::Y),
            Tax => Flags::Of(Registers::A | Registers::X),
            Tay => Flags::Of(Registers::A | Registers::Y),
            Ldx | Inx | Dex => Flags::Of(Registers::X),
            Ldy | Iny | Dey => Flags::Of(Registers::Y),
            Asl | Lsr | Rol | Ror | Inc | Dec if *operand == Operand::Acc => Flags::Of(Registers::A),
            Cmp | Cpx | Cpy | Asl | Lsr | Rol | Ror | Inc | Dec | Bit | Jsr | Rts => Flags::Sets,
            _ => Flags::Reads,
        }
    }

    /// The branch that is taken when this one is not, for a conditional branch.
    pub fn opposite(self) -> Option<Op> {
        use Op::*;
        Some(match self {
            Beq => Bne,
            Bne => Beq,
            Bcc => Bcs,
            Bcs => Bcc,
            Bmi => Bpl,
            Bpl => Bmi,
            Bvc => Bvs,
            Bvs => Bvc,
            _ => return None,
        })
    }

    /// Whether the opcode is a conditional branch or `bra`.
    pub fn is_branch(self) -> bool {
        self == Op::Bra || self.opposite().is_some()
    }
}

/// An index register.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Index {
    X,
    Y,
}

/// An operand and its addressing form. A name is a zero-page cell (`rc2`), a
/// spill cell, a label or a symbol; [`Operand::zero_page`] tells which.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Operand {
    None,
    /// `a`, for a shift or `inc`/`dec`.
    Acc,
    /// `#` and the expression.
    Imm(String),
    Direct(String),
    Indexed(String, Index),
    /// `(name),y`
    IndirectY(String),
    /// `(name,x)`
    IndirectX(String),
    /// `(name)`
    Indirect(String),
}

impl Operand {
    /// The operand written `text`.
    pub fn parse(text: &str) -> Operand {
        if text.is_empty() {
            return Operand::None;
        }
        if text == "a" {
            return Operand::Acc;
        }
        if let Some(value) = text.strip_prefix('#') {
            return Operand::Imm(value.to_owned());
        }
        if let Some(inner) = text.strip_prefix('(') {
            if let Some(name) = inner.strip_suffix("),y") {
                return Operand::IndirectY(name.to_owned());
            }
            if let Some(name) = inner.strip_suffix(",x)") {
                return Operand::IndirectX(name.to_owned());
            }
            if let Some(name) = inner.strip_suffix(')') {
                return Operand::Indirect(name.to_owned());
            }
        }
        for (suffix, index) in [(",x", Index::X), (",y", Index::Y)] {
            if let Some(name) = text.strip_suffix(suffix) {
                return Operand::Indexed(name.to_owned(), index);
            }
        }
        Operand::Direct(text.to_owned())
    }

    /// The cell or symbol an operand names, `None` for an immediate, `a` or no
    /// operand.
    pub fn name(&self) -> Option<&str> {
        match self {
            Operand::None | Operand::Acc | Operand::Imm(_) => None,
            Operand::Direct(n)
            | Operand::Indexed(n, _)
            | Operand::IndirectY(n)
            | Operand::IndirectX(n)
            | Operand::Indirect(n) => Some(n),
        }
    }

    /// Whether the operand names an imaginary register `rcN`, which the
    /// platform's equates place in zero page.
    pub fn zero_page(&self) -> bool {
        self.name().is_some_and(|n| {
            n.strip_prefix("rc").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
    }

    /// Whether the operand is a plain `rcN` or spill cell (`s_...`): a byte
    /// the code owns, addressed directly.
    pub fn is_cell(&self) -> bool {
        match self {
            Operand::Direct(n) => n.starts_with("rc") || n.starts_with("s_"),
            _ => false,
        }
    }
}

impl fmt::Display for Operand {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Operand::None => Ok(()),
            Operand::Acc => f.write_str("a"),
            Operand::Imm(v) => write!(f, "#{v}"),
            Operand::Direct(n) => f.write_str(n),
            Operand::Indexed(n, Index::X) => write!(f, "{n},x"),
            Operand::Indexed(n, Index::Y) => write!(f, "{n},y"),
            Operand::IndirectY(n) => write!(f, "({n}),y"),
            Operand::IndirectX(n) => write!(f, "({n},x)"),
            Operand::Indirect(n) => write!(f, "({n})"),
        }
    }
}

/// One instruction.
#[derive(Clone, Debug)]
pub struct Inst {
    pub op: Op,
    pub operand: Operand,
    /// The source place it came from (`MInst::origin`, numbered from 1; 0 for
    /// none). Not part of equality, so `-g` changes no pass's decision.
    pub place: u32,
}

impl PartialEq for Inst {
    fn eq(
        &self,
        other: &Inst,
    ) -> bool {
        self.op == other.op && self.operand == other.operand
    }
}

impl Eq for Inst {}

impl Inst {
    pub fn new(
        op: Op,
        operand: Operand,
    ) -> Inst {
        Inst { op, operand, place: 0 }
    }

    /// What it does to the zero and sign flags.
    pub fn flags(&self) -> Flags {
        self.op.flags(&self.operand)
    }

    /// The label a branch or jump goes to.
    pub fn target(&self) -> Option<&str> {
        match (&self.operand, self.op) {
            (Operand::Direct(label), Op::Jmp) => Some(label),
            (Operand::Direct(label), op) if op.is_branch() => Some(label),
            _ => None,
        }
    }

    /// Its size in bytes, at most what the assembler emits: a form the
    /// assembler picks (zero page or absolute) is counted as absolute unless
    /// the operand is a zero-page register `rcN`.
    pub fn bytes(&self) -> usize {
        use Op::*;
        match (&self.operand, self.op) {
            (Operand::None | Operand::Acc, _) => 1,
            (_, Jmp | Jsr) => 3,
            (_, op) if op.is_branch() => 2,
            (Operand::Imm(_), _) => 2,
            (Operand::IndirectY(_) | Operand::IndirectX(_), _) if self.operand.zero_page() => 2,
            // zero page has `m,x` for all but `ldx` and `stx`, and `m,y` for
            // those
            (Operand::Indexed(_, index), op) if self.operand.zero_page() => {
                let has = match index {
                    Index::X => !matches!(op, Ldx | Stx),
                    Index::Y => matches!(op, Ldx | Stx),
                };
                if has { 2 } else { 3 }
            }
            (Operand::Direct(_), _) if self.operand.zero_page() => 2,
            _ => 3,
        }
    }
}

impl fmt::Display for Inst {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self.operand {
            Operand::None => write!(f, "  {}", self.op.name()),
            _ => write!(f, "  {} {}", self.op.name(), self.operand),
        }
    }
}

/// A line of a function.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Line {
    Label(String),
    Inst(Inst),
    /// A directive or anything else: a barrier for the passes.
    Raw(String),
}

impl Line {
    /// The line printed `text`, without its newline.
    pub fn parse(text: &str) -> Line {
        if let Some(body) = text.strip_prefix("  ") {
            let (name, operand) = body.trim().split_once(' ').unwrap_or((body.trim(), ""));
            if let Some(op) = Op::parse(name) {
                return Line::Inst(Inst::new(op, Operand::parse(operand.trim())));
            }
        } else if let Some(label) = text.strip_suffix(':').filter(|l| !l.is_empty() && !l.contains(' ')) {
            return Line::Label(label.to_owned());
        }
        Line::Raw(text.to_owned())
    }

    pub fn inst(&self) -> Option<&Inst> {
        match self {
            Line::Inst(inst) => Some(inst),
            _ => None,
        }
    }

    /// The name of the label this line is.
    pub fn label(&self) -> Option<&str> {
        match self {
            Line::Label(name) => Some(name),
            _ => None,
        }
    }
}

impl fmt::Display for Line {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Line::Label(label) => write!(f, "{label}:"),
            Line::Inst(inst) => inst.fmt(f),
            Line::Raw(text) => f.write_str(text),
        }
    }
}

/// What reads cells besides the instructions of a function: its return and the
/// calls of the functions of the program (see [`Asm::cell_callees`]).
#[derive(Clone, Copy)]
pub struct CellReads<'a> {
    /// The cells a `rts` returns.
    pub results: &'a std::collections::BTreeSet<String>,
    /// The scratch cells each callee is passed.
    pub callees: &'a std::collections::BTreeMap<String, std::collections::BTreeSet<u8>>,
}

/// The lines of a function, and where its labels are.
///
/// Reads and edits go through to the list; an edit forgets the labels, and the
/// first question after it finds them all in one walk. Each question was a walk
/// of its own, one or more a branch: quadratic, a sixth of the -Os compile of
/// div_constants_ulong.
#[derive(Clone, Default, Debug)]
pub struct Lines {
    list: Vec<Line>,
    /// By the hash of the name, or the next free key after it where names
    /// collide. The names stay in the lines: a copy of each would be an
    /// allocation a label after every edit.
    labels: std::cell::OnceCell<HashMap<u64, Label>>,
}

/// A label: its first line, and how many lines name it.
#[derive(Clone, Copy, Debug)]
struct Label {
    at: usize,
    references: usize,
}

impl Lines {
    /// The first line that is the label `name`.
    pub fn label(
        &self,
        name: &str,
    ) -> Option<usize> {
        self.known(name).map(|label| label.at)
    }

    /// How many lines name the label `name`: a branch or jump to it, or a
    /// directive. None is known of a name that is no label here.
    pub fn references(
        &self,
        name: &str,
    ) -> Option<usize> {
        self.known(name).map(|label| label.references)
    }

    fn known(
        &self,
        name: &str,
    ) -> Option<&Label> {
        let labels = self.labels();
        labels.get(&self.key(labels, name))
    }

    /// The key of the label `name` in `labels`, or the one it would take.
    fn key(
        &self,
        labels: &HashMap<u64, Label>,
        name: &str,
    ) -> u64 {
        let mut key = FxBuild::default().hash_one(name);
        while labels.get(&key).is_some_and(|label| self.name(label) != name) {
            key = key.wrapping_add(1);
        }
        key
    }

    fn name(
        &self,
        label: &Label,
    ) -> &str {
        self.list[label.at].label().expect("the line is a label")
    }

    fn labels(&self) -> &HashMap<u64, Label> {
        self.labels.get_or_init(|| {
            let names = || self.list.iter().enumerate().filter_map(|(at, line)| Some((at, line.label()?)));
            let mut labels = HashMap::with_capacity_and_hasher(names().count(), FxBuild::default());
            for (at, name) in names() {
                labels.entry(self.key(&labels, name)).or_insert(Label { at, references: 0 });
            }
            for line in &self.list {
                match line {
                    Line::Inst(inst) => {
                        if let Some(name) = inst.operand.name()
                            && let Some(label) = labels.get_mut(&self.key(&labels, name))
                        {
                            label.references += 1;
                        }
                    }
                    Line::Raw(text) => {
                        for label in labels.values_mut() {
                            label.references += usize::from(text.contains(self.name(label)));
                        }
                    }
                    Line::Label(_) => {}
                }
            }
            labels
        })
    }
}

impl std::ops::Deref for Lines {
    type Target = Vec<Line>;

    fn deref(&self) -> &Vec<Line> {
        &self.list
    }
}

impl std::ops::DerefMut for Lines {
    fn deref_mut(&mut self) -> &mut Vec<Line> {
        self.labels.take();
        &mut self.list
    }
}

impl From<Vec<Line>> for Lines {
    fn from(list: Vec<Line>) -> Self {
        Self { list, labels: Default::default() }
    }
}

impl IntoIterator for Lines {
    type Item = Line;
    type IntoIter = std::vec::IntoIter<Line>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.into_iter()
    }
}

impl PartialEq for Lines {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        self.list == other.list
    }
}

impl Eq for Lines {}

/// The lines of a function, written to as text and kept as [`Line`]s.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Asm {
    pub lines: Lines,
    /// The function returns nothing in `a`: a `rts` does not read it.
    pub no_a_result: bool,
    /// The routines this function calls with an argument in `a` (as written
    /// after `jsr`).
    pub a_callees: std::collections::BTreeSet<String>,
    /// The function returns nothing in `x`: a `rts` does not read it.
    pub no_x_result: bool,
    /// The routines this function calls with an argument in `x`. A call to any
    /// other that is not a runtime routine (`__`) writes `x` as a result: the
    /// `mos` convention passes arguments in `rc2..` and returns `a:x`.
    pub x_callees: std::collections::BTreeSet<String>,
    /// The function returns nothing in `y`: a `rts` does not read it.
    pub no_y_result: bool,
    /// The scratch cells (`rc16`..) each routine this function calls is passed
    /// an argument in: a call of a function of the program reads them
    /// (`calling.toml` `[mos_private]`), where a runtime routine's text names
    /// what it reads. A callee with none maps to an empty set.
    pub cell_callees: std::sync::Arc<std::collections::BTreeMap<String, std::collections::BTreeSet<u8>>>,
    /// The cells a `rts` returns (`rc2`, `rc3` for a long): every other
    /// caller-saved cell is dead there.
    pub result_cells: std::collections::BTreeSet<String>,
    /// The routines this function calls with an argument in `y` (see
    /// [`Self::x_callees`]).
    pub y_callees: std::collections::BTreeSet<String>,
    /// The 65C02 subtarget: `stz` exists.
    pub cmos: bool,
    /// The place the instructions written from now on get.
    pub place: u32,
    /// What was written since the last newline.
    pending: String,
}

impl Asm {
    pub fn new() -> Asm {
        Asm::default()
    }

    /// What a return and a call read of the cells, for the dead-store scans.
    pub fn cell_reads(&self) -> CellReads<'_> {
        CellReads { results: &self.result_cells, callees: &self.cell_callees }
    }

    /// A pass's candidate: `self` with `lines` instead. Every other field
    /// (`a_callees`, the result flags, `result_cells`) decides what the
    /// cleanup may drop, so all are named: a field added to [`Asm`] fails
    /// to build here until it is carried.
    pub fn candidate_from(
        &self,
        lines: Vec<Line>,
    ) -> Asm {
        let Asm {
            lines: _,
            no_a_result,
            a_callees,
            no_x_result,
            x_callees,
            no_y_result,
            result_cells,
            cell_callees,
            y_callees,
            cmos,
            place,
            pending,
        } = self;
        Asm {
            lines: lines.into(),
            no_a_result: *no_a_result,
            a_callees: a_callees.clone(),
            no_x_result: *no_x_result,
            x_callees: x_callees.clone(),
            no_y_result: *no_y_result,
            result_cells: result_cells.clone(),
            cell_callees: cell_callees.clone(),
            y_callees: y_callees.clone(),
            cmos: *cmos,
            place: *place,
            pending: pending.clone(),
        }
    }

    /// The lines of `text`.
    pub fn parse(text: &str) -> Asm {
        let mut asm = Asm::new();
        asm.push_str(text);
        asm
    }

    /// Appends `text`; each line it completes is parsed.
    pub fn push_str(
        &mut self,
        text: &str,
    ) {
        self.pending.push_str(text);
        while let Some(end) = self.pending.find('\n') {
            let line: String = self.pending.drain(..=end).collect();
            let mut line = Line::parse(&line[..line.len() - 1]);
            if let Line::Inst(inst) = &mut line {
                inst.place = self.place;
            }
            self.lines.push(line);
        }
    }

    /// The last line written, if it is an instruction.
    pub fn last_inst(&self) -> Option<&Inst> {
        self.lines.last().and_then(Line::inst)
    }

    /// Removes the last line.
    pub fn pop(&mut self) -> Option<Line> {
        self.lines.pop()
    }

    /// The text of the lines.
    pub fn text(&self) -> String {
        self.to_string()
    }
}

impl fmt::Write for Asm {
    fn write_str(
        &mut self,
        text: &str,
    ) -> fmt::Result {
        self.push_str(text);
        Ok(())
    }
}

impl fmt::Display for Asm {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        for line in self.lines.iter() {
            writeln!(f, "{line}")?;
        }
        f.write_str(&self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place on an instruction must not change what any pass sees: the
    /// peepholes compare instructions, and `-g` may not change the code.
    #[test]
    fn a_written_instruction_has_the_current_place_and_equals_one_without() {
        let mut asm = Asm::new();
        asm.place = 3;
        asm.push_str("  lda #1\n");
        let Line::Inst(inst) = &asm.lines[0] else { panic!("{:?}", asm.lines) };
        assert_eq!(inst.place, 3);
        assert_eq!(*inst, Inst::new(Op::Lda, Operand::parse("#1")));
    }

    /// The labels are found again after any edit: a place or a count kept from
    /// before it would send a pass to the wrong line.
    #[test]
    fn an_edit_of_the_lines_forgets_where_the_labels_were() {
        let mut asm = Asm::parse("  bne lb\nla:\n  jmp la\nlb:\n  rts\n");
        assert_eq!((asm.lines.label("la"), asm.lines.references("la")), (Some(1), Some(1)));
        assert_eq!((asm.lines.label("lb"), asm.lines.references("lb")), (Some(3), Some(1)));
        asm.lines.remove(0);
        assert_eq!((asm.lines.label("lb"), asm.lines.references("lb")), (Some(2), Some(0)));
        asm.lines[2] = Line::Label("lc".to_owned());
        assert_eq!((asm.lines.label("lb"), asm.lines.references("lb")), (None, None));
        assert_eq!(asm.lines.label("lc"), Some(2));
        asm.lines.push(Line::Raw("  .addr lc, la\n".to_owned()));
        assert_eq!((asm.lines.references("lc"), asm.lines.references("la")), (Some(1), Some(2)));
        asm.lines.push(Line::Label("la".to_owned()));
        assert_eq!(asm.lines.label("la"), Some(0));
    }
}
