//! Clang's inline assembly (`call void asm sideeffect ...`) as llrm's
//! inline-code intrinsics.
//!
//! A run of adjacent asm calls is one block, assembled to bytes by the caller.
//! Each memory operand (`$n` in the text) becomes a placeholder displacement
//! that the intrinsic's name patches back: a local is a frame place of
//! `llrm.ia16.code.*`, which answers `dx:ax`; a global is a symbol fixup of
//! `llrm.ia16.asm.*`. A run that ends a function (the result is loaded from a
//! slot nothing stored) is the function's result, as Borland leaves it in
//! `dx:ax`.

use llrm_target::inline_asm::InlineAsm;

/// A displacement no real instruction of the block carries; operand `k` takes
/// `PLACE + 4 * k`.
const PLACE: u32 = 0x7001;

#[derive(Debug, PartialEq)]
struct Call {
    text: String,
    constraints: String,
    /// Each operand's value: `@name` or `%name`, and its element type.
    operands: Vec<(String, String)>,
}

/// `text` with every asm run replaced; `assemble` turns Intel-syntax source
/// (16-bit code) into bytes.
pub fn translate(
    text: &str,
    facts: &InlineAsm,
    assemble: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<String, String> {
    let asm = llrm_target::registers::asm_names(&facts.registers);
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut declares: Vec<String> = Vec::new();
    let mut blocks = 0;
    let mut at = 0;
    while at < lines.len() {
        if is_empty_asm(lines[at]) {
            let (call, declare) = empty_block(lines[at])?;
            out.push(apart(call, declare, &mut declares));
            at += 1;
            continue;
        }
        if is_register_asm(lines[at]) {
            let (call, declare) = register_block(lines[at], facts, &asm, assemble)?;
            out.push(apart(call, declare, &mut declares));
            at += 1;
            continue;
        }
        if !is_asm(lines[at]) {
            out.push(lines[at].to_owned());
            at += 1;
            continue;
        }
        let mut run = Vec::new();
        while at < lines.len() && is_asm(lines[at]) && !is_empty_asm(lines[at]) {
            run.push(parse(lines[at])?);
            at += 1;
        }
        let result = result_of(&lines, at);
        if result.is_some() {
            at += 1;
        }
        let (call, declare) = block(&run, result.as_ref(), blocks, facts, assemble)?;
        blocks += 1;
        out.push(apart(call.join("\n"), declare, &mut declares));
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    for declare in declares {
        joined.push_str(&declare);
        joined.push('\n');
    }
    Ok(joined)
}

// ---- Flat 32- and 64-bit code
// -------------------------------------------------------
//
// The same mechanism for flat code: an asm call whose operands sit at places
// the constraints name (`{eax}`, `{st}`, an address register for a memory
// operand) becomes a call of `llrm.ia32.asm.*` (`ia64` on x86-64), its bytes
// assembled here. A constraint that leaves the register to the allocator (`r`,
// `q`, `x`) takes the next register of the pool at the site, as `={..}` and
// `{..}` name one (DEVIATE: S2, the pin's `ISD::INLINEASM`, leaves the choice
// to the allocator); `g` and a constant are refused with their name.

/// The register file a flat block's mode names: the registers its target's
/// `@asm` line lists, with the family each belongs to.
struct Flat {
    /// `facts.bits` is the mode, the width of an address register, the prefix
    /// of the block's name; [`llrm_mir::intrinsics::AARCH64`] for AArch64.
    facts: InlineAsm,
    asm: Vec<String>,
    registers: Vec<llrm_target::registers::Register>,
    /// The registers a pool operand may take (the target's `@scratch`): the
    /// caller-saved ones, so the block's clobber costs no save.
    scratch: Vec<String>,
}

impl Flat {
    fn a64(&self) -> bool {
        self.facts.bits == llrm_mir::intrinsics::AARCH64
    }

    fn new(facts: InlineAsm) -> Flat {
        let text = &facts.registers;
        Flat {
            asm: llrm_target::registers::asm_names(text),
            registers: llrm_target::registers::parse(text).expect("a target's register file parses"),
            scratch: llrm_target::registers::scratch(text),
            facts,
        }
    }

    /// A constraint's register as the block's name carries it, an alias
    /// resolved.
    fn register(
        &self,
        name: &str,
    ) -> Result<String, String> {
        let name = self.facts.aliases.iter().find(|(alias, _)| *alias == name).map_or(name, |(_, register)| register);
        if self.asm.iter().any(|one| one == name) {
            Ok(name.to_owned())
        } else {
            Err(format!("asm: register {name} is not carried"))
        }
    }

    /// The register a name is a view of, to keep an address register off the
    /// ones the block names.
    fn root(
        &self,
        name: &str,
    ) -> String {
        self.registers.iter().find(|one| one.name == name).map_or(name, |one| one.root.as_str()).to_owned()
    }

    /// The view of `name`'s register an operand of the type `ty` takes in the
    /// block's text: `{cx}` holding an `i64` is `rcx`, an `i32` `ecx`. A
    /// register of no width (x87) and a type of none keep the name. On AArch64
    /// an integer of up to 32 bits is the `w` view, a pointer or `i64` the
    /// `x`, `float` the `s` and `double` the `d`; another type is refused.
    fn view(
        &self,
        name: &str,
        ty: &str,
    ) -> Result<String, String> {
        let int = ty.strip_prefix('i').and_then(|bits| bits.parse::<u32>().ok());
        let width = if self.a64() {
            match (ty, int) {
                ("float", _) => 32,
                ("double", _) => 64,
                ("ptr", _) => 64,
                // The narrowest view that holds the integer.
                (_, Some(bits @ 1..=64)) => {
                    let root = self.root(name);
                    match self
                        .registers
                        .iter()
                        .filter(|one| one.root == root && one.bits >= bits && self.asm.contains(&one.name))
                        .map(|one| one.bits)
                        .min()
                    {
                        Some(width) => width,
                        None => return Ok(name.to_owned()),
                    }
                }
                ("", _) => return Ok(name.to_owned()),
                _ => return Err(format!("asm: an operand of type {ty} is not carried")),
            }
        } else {
            match int {
                Some(bits) => bits,
                None if ty == "ptr" => u32::from(self.facts.bits),
                None => return Ok(name.to_owned()),
            }
        };
        let root = self.root(name);
        Ok(self
            .registers
            .iter()
            .find(|one| one.root == root && one.bits == width && self.asm.contains(&one.name))
            .map_or(name, |one| one.name.as_str())
            .to_owned())
    }

    /// The view of `name`'s register that an operand modifier of AArch64's
    /// (`${0:w}`, `:x`, `:s`, `:d`, `:q`) names.
    fn modified(
        &self,
        name: &str,
        modifier: &str,
    ) -> Result<String, String> {
        let (width, vector) = match modifier {
            "w" => (32, false),
            "x" => (64, false),
            "s" => (32, true),
            "d" => (64, true),
            "q" => (128, true),
            _ => return Err(format!("asm: operand modifier {modifier} is not carried")),
        };
        let root = self.root(name);
        if root.starts_with('v') != vector {
            return Err(format!("asm: operand modifier {modifier} on register {name}"));
        }
        let found = self
            .registers
            .iter()
            .find(|one| one.root == root && one.bits == width && self.asm.contains(&one.name))
            .ok_or_else(|| format!("asm: operand modifier {modifier} on register {name}"))?;
        // The 128-bit view of a vector register is written `q16`.
        Ok(if width == 128 { format!("q{}", &found.name[1..]) } else { found.name.clone() })
    }

    /// The vector registers an `x` operand may take, in the allocation order.
    fn vector_pool(&self) -> Vec<&str> {
        self.registers
            .iter()
            .filter(|one| {
                self.asm.contains(&one.name)
                    && if self.a64() {
                        // v16..v31: the caller-saved ones outside the
                        // arguments.
                        one.name.strip_prefix('v').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= 16)
                    } else {
                        one.name.starts_with("xmm")
                    }
            })
            .map(|one| one.name.as_str())
            .collect()
    }

    /// The registers a pointer may be passed in: address width, in the
    /// allocation order.
    fn pool(&self) -> Vec<&str> {
        if self.a64() {
            return self.scratch.iter().map(String::as_str).collect();
        }
        self.registers
            .iter()
            .filter(|one| u8::try_from(one.bits) == Ok(self.facts.bits) && self.asm.contains(&one.name))
            .map(|one| one.name.as_str())
            .collect()
    }
}

/// What an operand is in a flat block's text.
enum Place {
    /// A register and the view of it the operand's type takes.
    Register(String, String),
    /// An address register the pointer argument is passed in.
    Memory(String),
    /// A constant the block's text carries (`i`, `n`, `I`..`O`, `e`, `Z`),
    /// signed at the width of its type: no register, no argument of the call.
    Immediate(i128),
}

/// An integer literal operand `ty value` as (its zero-extended value, its
/// width).
fn integer_constant(
    ty: &str,
    value: &str,
) -> Option<(i128, u32)> {
    let width: u32 = ty.strip_prefix('i')?.parse().ok().filter(|width| (1..=64).contains(width))?;
    let value = match value {
        "true" => 1,
        "false" => 0,
        number => number.parse::<i128>().ok()?,
    };
    Some((value.rem_euclid(1 << width), width))
}

/// What an immediate operand prints as: its value sign-extended from its width
/// (a bool, the zero-extended one).
fn immediate_value(
    zero_extended: i128,
    width: u32,
) -> i128 {
    if width > 1 && zero_extended >= 1 << (width - 1) { zero_extended - (1 << width) } else { zero_extended }
}

/// The letters of an input constraint that takes a constant (`immediates`),
/// when the item is only such letters and register letters (`i`, `Ir`, `Nd`
/// after clang's rewrite is `N{dx}`: not this).
fn immediate_letters(
    item: &str,
    immediates: &[u8],
) -> Option<Vec<u8>> {
    let letters = item.bytes().all(|one| immediates.contains(&one) || b"rqm".contains(&one));
    let taken: Vec<u8> = item.bytes().filter(|one| immediates.contains(one)).collect();
    (letters && !taken.is_empty()).then_some(taken)
}

/// `text` with every asm call of flat code replaced by a call of its block
/// (`llrm.ia32.asm.*`, named by `facts.bits`).
pub fn translate_flat(
    text: &str,
    facts: InlineAsm,
    assemble: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<String, String> {
    let flat = &Flat::new(facts);
    let mut out: Vec<String> = Vec::new();
    let mut declares: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if !(trimmed.starts_with("call ") || trimmed.contains(" = call ")) || !trimmed.contains(" asm ") {
            out.push(line.to_owned());
            continue;
        }
        let (call, declare) = if is_empty_asm(line) { empty_block(line)? } else { flat_block(line, flat, assemble)? };
        out.push(apart(call, declare, &mut declares));
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    for declare in declares {
        joined.push_str(&declare);
        joined.push('\n');
    }
    Ok(joined)
}

/// The suffix of the `n`th block of one name and different operand types.
fn unique(n: usize) -> String {
    if n == 0 { String::new() } else { format!(".s{n}") }
}

/// `call`, renamed apart from the blocks `declares` holds: the name is the
/// bytes, registers and clobbers, so two blocks alike in those and unlike in
/// the types of their operands are two functions, and the later one takes a
/// suffix. Its declaration joins `declares`.
fn apart(
    mut call: String,
    mut declare: String,
    declares: &mut Vec<String>,
) -> String {
    let name = declare.split('"').nth(1).unwrap_or_default().to_owned();
    let signature = |declare: &str| declare.split_once("\"(").map(|(_, types)| types.to_owned());
    let mut suffix = 0;
    while let Some(taken) = declares.iter().find(|one| one.contains(&format!("@\"{name}{}\"", unique(suffix)))) {
        if signature(taken) == signature(&declare) {
            break;
        }
        suffix += 1;
    }
    if suffix > 0 {
        let renamed = format!("{name}{}", unique(suffix));
        call = call.replace(&format!("@\"{name}\""), &format!("@\"{renamed}\""));
        declare = declare.replace(&format!("@\"{name}\""), &format!("@\"{renamed}\""));
    }
    if !declares.contains(&declare) {
        declares.push(declare);
    }
    call
}

/// The top-level `, `-separated items of `text` (not inside parentheses or
/// braces).
fn split_top(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut items) = (0_i32, 0, Vec::new());
    let bytes = text.as_bytes();
    for (at, &byte) in bytes.iter().enumerate() {
        match byte {
            b'(' | b'{' | b'[' => depth += 1,
            b')' | b'}' | b']' => depth -= 1,
            b',' if depth == 0 => {
                items.push(text[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    if !text[start..].trim().is_empty() {
        items.push(text[start..].trim());
    }
    items
}

fn flat_block(
    line: &str,
    flat: &Flat,
    assemble: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<(String, String), String> {
    let line = line.trim();
    let (destination, call) = match line.split_once(" = call ") {
        Some((destination, rest)) => (Some(destination), rest),
        None => (None, line.strip_prefix("call ").ok_or("asm: not a call")?),
    };
    let (ret, rest) = call.split_once(" asm ").ok_or("asm: no asm")?;
    let (flags, ret) = flags_and_type(ret.trim_start_matches("addrspace(0) ").trim());
    let mut rest = rest;
    let (mut intel, mut volatile) = (false, false);
    loop {
        let Some(word) =
            ["sideeffect ", "inteldialect ", "alignstack ", "unwind "].iter().find(|w| rest.starts_with(**w))
        else {
            break;
        };
        intel |= *word == "inteldialect ";
        volatile |= *word == "sideeffect ";
        rest = &rest[word.len()..];
    }
    let (text, next) = quoted(rest, 0)?;
    let (constraints, next) = quoted(rest, next + 2)?;
    let arguments = rest[next..].strip_prefix('(').ok_or("asm: no arguments")?;
    let mut depth = 0;
    let end = arguments
        .char_indices()
        .find(|&(_, one)| {
            depth += i32::from(one == '(') - i32::from(one == ')');
            depth < 0
        })
        .map(|(at, _)| at)
        .ok_or("asm: unclosed arguments")?;
    // Each argument: its type and its value, without attributes.
    let arguments: Vec<(String, String)> = split_top(&arguments[..end])
        .into_iter()
        .map(|one| {
            let ty = one.split_whitespace().next().unwrap_or("").to_owned();
            let value = one.split_whitespace().last().unwrap_or("").to_owned();
            (ty, value)
        })
        .collect();
    let text = unescape(text)?;
    // AArch64 has no dialect alternatives: its braces are register lists, and
    // `${0:w}` is the modifier that says which view of an operand.
    let braces_outside_operands = text.match_indices('{').any(|(at, _)| !text[..at].ends_with('$'));
    if !flat.a64() && braces_outside_operands {
        return Err("asm: dialect alternatives and operand modifiers are not carried".into());
    }
    // Operands in LLVM's order: the constraints that are not clobbers.
    let mut operands: Vec<(String, Option<Place>)> = Vec::new();
    let (mut inputs, mut outputs, mut clobbers) = (Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new());
    let mut memory = volatile;
    let mut next_argument = 0;
    let mut input_values: Vec<(String, String)> = Vec::new();
    let mut named: Vec<String> = Vec::new();
    // First pass: the registers the block names, so an address register avoids
    // them.
    for item in constraint_items(constraints) {
        let inner = item.trim_start_matches(['=', '+', '&']);
        if let Some(name) = inner.strip_prefix('{').and_then(|one| one.strip_suffix('}')) {
            named.push(flat.root(&flat.register(name)?));
        } else if let Some(name) = item.strip_prefix("~{").and_then(|one| one.strip_suffix('}')) {
            if !["memory", "dirflag", "fpsr", "flags", "cc"].contains(&name) {
                named.push(flat.root(&flat.register(name)?));
            }
        }
    }
    let mut pool: Vec<&str> = flat.pool().into_iter().filter(|one| !named.contains(&flat.root(one))).collect();
    let mut direct_outputs: Vec<String> = Vec::new();
    // The types the outputs come back as, in order: the result, or its fields.
    let mut output_types = match ret.as_str() {
        "void" => Vec::new(),
        aggregate if aggregate.starts_with('{') => split_top(aggregate.trim_start_matches('{').trim_end_matches('}'))
            .into_iter()
            .map(|one| one.trim().to_owned())
            .collect(),
        one => vec![one.to_owned()],
    }
    .into_iter();
    for item in constraint_items(constraints) {
        let original = item;
        let mut item = item.to_owned();
        if let Some(immediates) = flat.facts.immediates
            && let Some(letters) = immediate_letters(&item, immediates.letters)
        {
            let argument = arguments.get(next_argument).ok_or("asm: an operand without an argument")?;
            match integer_constant(&argument.0, &argument.1) {
                Some((value, width)) if letters.iter().any(|letter| (immediates.fits)(*letter, value, width)) => {
                    next_argument += 1;
                    operands.push((item, Some(Place::Immediate(immediate_value(value, width)))));
                    continue;
                }
                _ => {
                    // A register alternative takes the operand as it is; none
                    // left: say what this constraint wanted.
                    item.retain(|one| matches!(one, 'r' | 'q' | 'm' | 'g'));
                    if item.is_empty() {
                        return Err(format!(
                            "asm: constraint {} takes a constant it accepts; the operand `{} {}` is not carried",
                            original, argument.0, argument.1
                        ));
                    }
                }
            }
        }
        let item = register_alternative(&item).unwrap_or(item);
        // Each operand of the block has a register of its own, so an
        // early-clobber output is never an input's register.
        let item = if flat.a64() { item.replace('&', "") } else { item };
        let item = item.as_str();
        if let Some(name) = item.strip_prefix("~{").and_then(|one| one.strip_suffix('}')) {
            match name {
                "memory" => memory = true,
                "dirflag" | "fpsr" | "flags" | "cc" => {}
                other => clobbers.push(flat.register(other)?),
            }
            continue;
        }
        if item.contains('&') || item.starts_with('+') {
            return Err(format!("asm: constraint {item} is not carried"));
        }
        if item == "=*m" || item == "*m" {
            let argument = arguments.get(next_argument).ok_or("asm: an operand without an argument")?;
            next_argument += 1;
            let register = if pool.is_empty() {
                return Err("asm: no register left for a memory operand".into());
            } else {
                pool.remove(0).to_owned()
            };
            memory = true;
            operands.push((item.to_owned(), Some(Place::Memory(register.clone()))));
            inputs.push(register);
            input_values.push(argument.clone());
        } else if let Some(name) = item.strip_prefix("={").and_then(|one| one.strip_suffix('}')) {
            let register = flat.register(name)?;
            let view = flat.view(&register, &output_types.next().unwrap_or_default())?;
            operands.push((item.to_owned(), Some(Place::Register(register.clone(), view))));
            outputs.push(register.clone());
            direct_outputs.push(register);
        } else if let Some(name) = item.strip_prefix('{').and_then(|one| one.strip_suffix('}')) {
            let register = flat.register(name)?;
            let argument = arguments.get(next_argument).ok_or("asm: an operand without an argument")?;
            next_argument += 1;
            let view = flat.view(&register, &argument.0)?;
            operands.push((item.to_owned(), Some(Place::Register(register.clone(), view))));
            inputs.push(register);
            input_values.push(argument.clone());
        } else if if flat.a64() {
            matches!(item, "r" | "w" | "=r" | "=w")
        } else {
            matches!(item, "r" | "q" | "x" | "=r" | "=q" | "=x")
        } {
            let output = item.starts_with('=');
            let register = if item.ends_with(if flat.a64() { 'w' } else { 'x' }) {
                let mut vectors = flat.vector_pool();
                vectors.retain(|one| !named.contains(&flat.root(one)));
                vectors.retain(|one| {
                    !operands.iter().any(|(_, place)| matches!(place, Some(Place::Register(taken, _)) if taken == one))
                });
                vectors.first().map(|one| (*one).to_owned())
            } else if pool.is_empty() {
                None
            } else {
                Some(pool.remove(0).to_owned())
            }
            .ok_or("asm: no register left for an operand")?;
            if output {
                let view = flat.view(&register, &output_types.next().unwrap_or_default())?;
                operands.push((item.to_owned(), Some(Place::Register(register.clone(), view))));
                outputs.push(register.clone());
                direct_outputs.push(register);
            } else {
                let argument = arguments.get(next_argument).ok_or("asm: an operand without an argument")?;
                next_argument += 1;
                let view = flat.view(&register, &argument.0)?;
                operands.push((item.to_owned(), Some(Place::Register(register.clone(), view))));
                inputs.push(register);
                input_values.push(argument.clone());
            }
        } else if !item.is_empty() && item.bytes().all(|one| one.is_ascii_digit()) {
            let tied: usize = item.parse().map_err(|_| "asm: a tie")?;
            let register = match operands.get(tied) {
                Some((_, Some(Place::Register(register, _)))) if direct_outputs.contains(register) => register.clone(),
                _ => return Err(format!("asm: constraint {item} ties to an operand that is not a fixed output")),
            };
            let argument = arguments.get(next_argument).ok_or("asm: an operand without an argument")?;
            next_argument += 1;
            let view = flat.view(&register, &argument.0)?;
            operands.push((item.to_owned(), Some(Place::Register(register.clone(), view))));
            inputs.push(register);
            input_values.push(argument.clone());
        } else {
            return Err(format!("asm: constraint {item} is not carried"));
        }
    }
    if next_argument != arguments.iter().filter(|one| !one.0.is_empty()).count() {
        return Err("asm: the arguments do not match the constraints".into());
    }
    let mut source = String::new();
    if !flat.a64() {
        source.push_str(if intel { ".intel_syntax noprefix\n" } else { "" });
        if let Some(mode) = flat.facts.mode {
            source.push_str(mode);
            source.push('\n');
        }
    }
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '$' && chars.get(at + 1) == Some(&'$') {
            source.push('$');
            at += 2;
        } else if chars[at] == '$' && chars.get(at + 1).is_some_and(char::is_ascii_digit)
            || chars[at] == '$' && chars.get(at + 1) == Some(&'{')
        {
            let braced = chars[at + 1] == '{';
            let first = at + 1 + usize::from(braced);
            let mut end = first;
            while chars.get(end).is_some_and(char::is_ascii_digit) {
                end += 1;
            }
            let n: usize = chars[first..end]
                .iter()
                .collect::<String>()
                .parse()
                .map_err(|_| "asm: an operand modifier without a number")?;
            let mut modifier = None;
            if braced {
                let close = chars[end..].iter().position(|one| *one == '}').ok_or("asm: an unclosed operand")? + end;
                if chars.get(end) == Some(&':') {
                    modifier = Some(chars[end + 1..close].iter().collect::<String>());
                } else if close != end {
                    return Err("asm: an operand modifier that is not carried".into());
                }
                end = close + 1;
            }
            let place = operands
                .get(n)
                .and_then(|(_, place)| place.as_ref())
                .ok_or("asm: an operand number past the constraints")?;
            if let Some(modifier) =
                modifier.as_deref().filter(|_| !flat.a64() && !matches!(place, Place::Immediate(..)))
            {
                return Err(format!("asm: operand modifier {modifier} is not carried"));
            }
            source.push_str(&match (place, intel) {
                (Place::Immediate(value), _) => match modifier.as_deref() {
                    Some("c" | "P") => value.to_string(),
                    Some("n") => (-value).to_string(),
                    Some(other) => return Err(format!("asm: operand modifier {other} is not carried")),
                    None if intel || flat.a64() => value.to_string(),
                    None => format!("${value}"),
                },
                (Place::Memory(register), _) if flat.a64() => format!("[{register}]"),
                (Place::Memory(register), false) => format!("(%{register})"),
                (Place::Memory(register), true) => format!("[{register}]"),
                (Place::Register(register, _), _) if modifier.is_some() => {
                    flat.modified(register, modifier.as_deref().unwrap_or_default())?
                }
                (Place::Register(_, view), false) if !flat.a64() => format!("%{view}"),
                (Place::Register(_, view), _) => view.clone(),
            });
            at = end;
        } else {
            source.push(chars[at]);
            at += 1;
        }
    }
    source.push('\n');
    let mut popped = false;
    if let Some(pop) = flat.facts.dead_stack_input
        && inputs.iter().any(|one| one == pop.register)
        && !clobbers.iter().chain(&outputs).any(|one| one == pop.register)
    {
        source.push_str(if intel { pop.intel } else { pop.att });
        source.push('\n');
        popped = true;
    }
    // An empty template (a barrier, `asm("" : "+r"(p))`) is no instruction:
    // nothing to assemble.
    let bytes = if text.trim().is_empty() && !popped { Vec::new() } else { assemble(&source)? };
    let name = llrm_mir::intrinsics::asm_name(&llrm_mir::intrinsics::AsmBlock {
        bits: flat.facts.bits,
        code: bytes,
        inputs,
        outputs,
        clobbers,
        memory,
        fixups: Vec::new(),
    });
    let types = input_values.iter().map(|(ty, _)| ty.as_str()).collect::<Vec<_>>().join(", ");
    let values = input_values.iter().map(|(ty, value)| format!("{ty} {value}")).collect::<Vec<_>>().join(", ");
    let call = format!(
        "  {}call {flags}{ret} @\"{name}\"({values})",
        destination.map_or(String::new(), |one| format!("{one} = "))
    );
    Ok((call, format!("declare {ret} @\"{name}\"({types})")))
}

/// An asm call that names registers: `%r = call { i16, i16 } asm sideeffect
/// "..", "={dx},={ax},{ax}"(i16 %x)`, which `#pragma aux` code comes out as.
fn is_register_asm(line: &str) -> bool {
    let line = line.trim_start();
    if !(line.contains("call ") && line.contains(" asm sideeffect ")) {
        return false;
    }
    let Some(from) = line.find(" asm sideeffect ") else { return false };
    let mut at = from + " asm sideeffect ".len();
    for word in ["inteldialect ", "alignstack ", "unwind "] {
        if line[at..].starts_with(word) {
            at += word.len();
        }
    }
    let Ok((_, next)) = quoted(line, at) else { return false };
    let Ok((constraints, _)) = quoted(line, next + 2) else { return false };
    constraint_items(constraints).any(|one| one.starts_with("={") || one.starts_with('{'))
}

/// A register's name as the backend takes it, among those the target's `@asm`
/// line lists (`asm`): its width is the name's.
fn register_name<'a>(
    name: &'a str,
    asm: &[String],
) -> Result<&'a str, String> {
    if asm.iter().any(|one| one == name) { Ok(name) } else { Err(format!("asm: register {name} is not carried")) }
}

/// One register-declared asm call as a call of `llrm.ia16.asm.*`, and the
/// declaration of that.
fn register_block(
    line: &str,
    facts: &InlineAsm,
    asm: &[String],
    assemble: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<(String, String), String> {
    let line = line.trim();
    let (destination, call) = match line.split_once(" = call ") {
        Some((destination, rest)) => (Some(destination), rest),
        None => (None, line.strip_prefix("call ").ok_or("asm: not a call")?),
    };
    let (ret, rest) = call.split_once(" asm sideeffect ").ok_or("asm: no asm")?;
    let (flags, ret) = flags_and_type(ret.trim_start_matches("addrspace(0) ").trim());
    let mut at = 0;
    for word in ["inteldialect ", "alignstack ", "unwind "] {
        if rest[at..].starts_with(word) {
            at += word.len();
        }
    }
    let (text, next) = quoted(rest, at)?;
    let (constraints, next) = quoted(rest, next + 2)?;
    let arguments = rest[next..].strip_prefix('(').ok_or("asm: no arguments")?;
    let mut depth = 0;
    let end = arguments
        .char_indices()
        .find(|&(_, one)| {
            depth += i32::from(one == '(') - i32::from(one == ')');
            depth < 0
        })
        .map(|(at, _)| at)
        .ok_or("asm: unclosed arguments")?;
    let arguments = &arguments[..end];
    let (mut inputs, mut outputs, mut clobbers, mut memory) = (Vec::new(), Vec::new(), Vec::new(), false);
    for item in constraint_items(constraints) {
        if let Some(name) = item.strip_prefix("={").and_then(|one| one.strip_suffix('}')) {
            outputs.push(register_name(name, asm)?.to_owned());
        } else if let Some(name) = item.strip_prefix('{').and_then(|one| one.strip_suffix('}')) {
            inputs.push(register_name(name, asm)?.to_owned());
        } else if let Some(name) = item.strip_prefix("~{").and_then(|one| one.strip_suffix('}')) {
            if name == "memory" {
                memory = true;
            } else if !["dirflag", "fpsr", "flags"].contains(&name) {
                clobbers.push(register_name(name, asm)?.to_owned());
            }
        } else {
            return Err(format!("asm: constraint {item} is not carried"));
        }
    }
    let bytes = assemble(&format!("{}{}\n", intel_source(facts), unescape(text)?))?;
    let name = llrm_mir::intrinsics::asm_name(&llrm_mir::intrinsics::AsmBlock {
        bits: facts.bits,
        code: bytes,
        inputs,
        outputs,
        clobbers,
        memory,
        fixups: Vec::new(),
    });
    let types = arguments
        .split(", ")
        .filter(|one| !one.is_empty())
        .map(|one| one.split_once(' ').map_or(one, |(ty, _)| ty).to_owned())
        .collect::<Vec<_>>()
        .join(", ");
    let call = format!(
        "  {}call {flags}{ret} @\"{name}\"({arguments})",
        destination.map_or(String::new(), |one| format!("{one} = "))
    );
    Ok((call, format!("declare {ret} @\"{name}\"({types})")))
}

/// `text` with each empty asm call as a call of a block of no instruction set:
/// all a target without inline-assembly facts takes of its asm.
pub fn with_empty_asm_hidden(text: &str) -> Result<String, String> {
    let mut out: Vec<String> = Vec::new();
    let mut declares: Vec<String> = Vec::new();
    for line in text.lines() {
        if !is_empty_template(line) {
            out.push(line.to_owned());
            continue;
        }
        let (call, declare) = empty_block(line)?;
        out.push(apart(call, declare, &mut declares));
    }
    out.extend(declares);
    let mut joined = out.join("\n");
    joined.push('\n');
    Ok(joined)
}

/// An empty asm call as a call of `llrm.asm.*`, a block of no instruction set,
/// and its declaration: no instruction, but the call keeps what it may read
/// and write (`~{memory}`, its attribute groups) and its operands escape, as
/// the asm did. An output is tied to an input (`"+r"(p)`, `=r,0`): both are
/// named [`TIED`] with the output's number, and the block's value is that
/// input's, opaque as the asm's was. Every backend lowers it to a node on the
/// chain that emits nothing, or a copy of the tied input.
fn empty_block(line: &str) -> Result<(String, String), String> {
    let (destination, call) = match line.trim().split_once(" = ") {
        Some((destination, call)) => (Some(destination), call),
        None => (None, line.trim()),
    };
    let call = ["tail ", "musttail ", "notail "].iter().find_map(|one| call.strip_prefix(one)).unwrap_or(call);
    let call = call.strip_prefix("call ").ok_or("asm: not a call")?;
    let (returns, rest) = call.split_once(" asm ").ok_or("asm: no asm")?;
    let mut at = 0;
    for word in ["sideeffect ", "inteldialect ", "alignstack ", "unwind "] {
        if rest[at..].starts_with(word) {
            at += word.len();
        }
    }
    let (_, next) = quoted(rest, at)?;
    let (constraints, next) = quoted(rest, next + 2)?;
    let arguments = rest[next..].strip_prefix('(').ok_or("asm: no arguments")?;
    let mut depth = 0;
    let end = arguments
        .char_indices()
        .find(|&(_, one)| {
            depth += i32::from(one == '(') - i32::from(one == ')');
            depth < 0
        })
        .map(|(at, _)| at)
        .ok_or("asm: unclosed arguments")?;
    // the call site's attribute groups (`#1 = { nounwind memory(none) }`):
    // what the asm reads and writes; its metadata (`!srcloc`) is the asm's
    let groups: Vec<&str> = arguments[end + 1..].split([' ', ',']).filter(|one| one.starts_with('#')).collect();
    // `elementtype(T)` belongs to asm operands only
    let arguments: Vec<String> = split_top(&arguments[..end])
        .into_iter()
        .filter(|one| !one.trim().is_empty())
        .map(|one| {
            match one.split_once("elementtype(").and_then(|(head, tail)| Some((head, tail.split_once(") ")?.1))) {
                Some((head, value)) => format!("{head}{value}"),
                None => one.to_owned(),
            }
        })
        .collect();
    let types = arguments
        .iter()
        .map(|one| one.split_once(' ').map_or(one.as_str(), |(ty, _)| ty))
        .collect::<Vec<_>>()
        .join(", ");
    let operands: Vec<&str> = constraint_items(constraints).filter(|one| !one.starts_with('~')).collect();
    let (outputs, inputs) = tied_operands(&operands, constraints)?;
    let name = llrm_mir::intrinsics::asm_name(&llrm_mir::intrinsics::AsmBlock {
        bits: llrm_mir::intrinsics::NO_ISA,
        code: Vec::new(),
        inputs,
        outputs,
        clobbers: Vec::new(),
        memory: constraint_items(constraints).any(|one| one == "~{memory}"),
        fixups: Vec::new(),
    });
    let (flags, returns) = flags_and_type(&without_callee_address_space(returns.trim()));
    let groups = groups.iter().map(|one| format!(" {one}")).collect::<String>();
    let call = format!("call {flags}{returns} @\"{name}\"({}){groups}", arguments.join(", "));
    let call = match destination {
        Some(destination) => format!("  {destination} = {call}"),
        None => format!("  {call}"),
    };
    Ok((call, format!("declare {returns} @\"{name}\"({types})")))
}

/// A call's result text as its fast-math flags (`fast `, `nnan ninf `), which
/// stay on the call, and its type, all a declaration takes.
fn flags_and_type(returns: &str) -> (String, String) {
    let words: Vec<&str> = returns.split_whitespace().collect();
    let flags = words.iter().take_while(|word| llrm_mir::opcode::Flags::is_fast_math_name(word)).count();
    let leading: String = words[..flags].iter().map(|word| format!("{word} ")).collect();
    (leading, words[flags..].join(" "))
}

/// A call's result text without the callee's `addrspace(N)` (`call addrspace(0)
/// void asm ...`, x86_16's function address space): a declaration has none,
/// and the block is declared in the program's own. An `addrspace` after `ptr`
/// belongs to the type and stays.
fn without_callee_address_space(returns: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for word in returns.split_whitespace() {
        if word.starts_with("addrspace(") && words.last() != Some(&"ptr") {
            continue;
        }
        words.push(word);
    }
    words.join(" ")
}

/// What names an operand of an empty block tied to its output `n`:
/// `tie<n>`, no register of any target.
const TIED: &str = "tie";

/// The names of an empty block's outputs and inputs: none without an output;
/// else its one output, a general register (`=r`), and the input tied to it
/// both [`TIED`], any other input `in`. An output tied to no input has no
/// value, and a register class other than `r` is a target's fact this path
/// has not.
fn tied_operands(
    operands: &[&str],
    constraints: &str,
) -> Result<(Vec<String>, Vec<String>), String> {
    let outputs: Vec<&&str> = operands.iter().filter(|one| one.starts_with('=')).collect();
    if outputs.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    if outputs.len() != 1 {
        return Err(format!("asm: an empty block with outputs other than one: `{constraints}`"));
    }
    if *outputs[0] != "=r" {
        return Err(format!("asm: an empty block's output other than a general register: `{constraints}`"));
    }
    let inputs: Vec<String> = operands
        .iter()
        .filter(|one| !one.starts_with('='))
        .map(|one| if *one == "0" { format!("{TIED}0") } else { "in".to_owned() })
        .collect();
    if !inputs.iter().any(|one| one.starts_with(TIED)) {
        return Err(format!("asm: an empty block whose output is tied to no input: `{constraints}`"));
    }
    Ok((vec![format!("{TIED}0")], inputs))
}

/// `asm volatile ("" : : "g" (p) : "memory")`: no instruction, only an
/// optimisation barrier.
fn is_empty_asm(line: &str) -> bool {
    is_asm(line) && !line.contains(" = call ") && is_empty_template(line)
}

/// A call of an asm whose template is empty, of any result and dialect.
fn is_empty_template(line: &str) -> bool {
    let line = line.trim_start();
    let call = line.split_once(" = ").map_or(line, |(_, call)| call);
    let call = ["tail ", "musttail ", "notail "].iter().find_map(|one| call.strip_prefix(one)).unwrap_or(call);
    let Some((_, mut rest)) = call.strip_prefix("call ").and_then(|call| call.split_once(" asm ")) else {
        return false;
    };
    for word in ["sideeffect ", "inteldialect ", "alignstack ", "unwind "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    rest.starts_with("\"\",")
}

fn is_asm(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("call ") && line.contains(" asm sideeffect ")
}

/// `(destination, type)` where `lines[at..]` is `%v = load T, ptr %slot`, then
/// `ret T %v`, and nothing else names the slot but its `alloca`: clang's slot
/// for the value of a function that ends without `return`. A slot something
/// stores is a variable the function returns.
fn result_of(
    lines: &[&str],
    at: usize,
) -> Option<(String, String)> {
    let load = lines.get(at)?;
    let (destination, rest) = load.trim().split_once(" = load ")?;
    let (ty, rest) = rest.split_once(',')?;
    if lines.get(at + 1)?.trim() != format!("ret {ty} {destination}") {
        return None;
    }
    let slot = rest.trim().strip_prefix("ptr ")?.split(',').next()?;
    let from = lines[..at].iter().rposition(|line| line.starts_with("define "))?;
    let to = lines[at..].iter().position(|line| *line == "}").map_or(lines.len(), |end| at + end);
    let names = |line: &str| {
        line.match_indices(slot).any(|(found, _)| {
            !line[found + slot.len()..].starts_with(|c: char| c.is_alphanumeric() || "._".contains(c))
        })
    };
    let alloca = format!("{slot} = alloca ");
    let untouched = slot.starts_with('%')
        && (from..to).all(|line| line == at || !names(lines[line]) || lines[line].trim().starts_with(&alloca));
    untouched.then(|| (destination.to_owned(), ty.to_owned()))
}

fn unescape(quoted: &str) -> Result<String, String> {
    let bytes = quoted.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' {
            let hex = quoted.get(at + 1..at + 3).ok_or("asm: a bad escape")?;
            if hex == "\\\\" || bytes.get(at + 1) == Some(&b'\\') {
                out.push(b'\\');
                at += 2;
            } else {
                out.push(u8::from_str_radix(hex, 16).map_err(|_| format!("asm: escape \\{hex}"))?);
                at += 3;
            }
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "asm: text is not UTF-8".to_owned())
}

/// The text between the quote that opens at `from` and the one that closes it.
fn quoted(
    line: &str,
    from: usize,
) -> Result<(&str, usize), String> {
    let bytes = line.as_bytes();
    if bytes.get(from) != Some(&b'"') {
        return Err(format!("asm: expected a string in `{line}`"));
    }
    let mut at = from + 1;
    while at < bytes.len() && bytes[at] != b'"' {
        at += if bytes[at] == b'\\' { 2 } else { 1 };
    }
    Ok((&line[from + 1..at], at + 1))
}

fn parse(line: &str) -> Result<Call, String> {
    if line.contains(" = call ") {
        return Err("asm: a block that answers a value is not carried".into());
    }
    let after = line.find(" asm sideeffect ").ok_or("asm: no asm")? + " asm sideeffect ".len();
    let mut at = after;
    for word in ["inteldialect ", "alignstack ", "unwind "] {
        if line[at..].starts_with(word) {
            at += word.len();
        }
    }
    let (text, next) = quoted(line, at)?;
    let (constraints, next) = quoted(line, next + 2)?;
    let rest = line[next..].strip_prefix('(').ok_or("asm: no arguments")?;
    let mut depth = 0;
    let end = rest
        .char_indices()
        .find(|&(_, one)| {
            depth += i32::from(one == '(') - i32::from(one == ')');
            depth < 0
        })
        .map(|(at, _)| at)
        .ok_or("asm: unclosed arguments")?;
    let args = &rest[..end];
    let mut operands = Vec::new();
    for argument in args.split(", ptr ").filter(|one| !one.trim().is_empty()) {
        let argument = argument.trim().trim_start_matches("ptr ");
        let rest = argument.strip_prefix("elementtype(").ok_or("asm: an operand that is not a memory place")?;
        let (element, value) = rest.split_once(") ").ok_or("asm: an operand")?;
        operands.push((value.trim().to_owned(), element.to_owned()));
    }
    Ok(Call { text: unescape(text)?, constraints: constraints.to_owned(), operands })
}

/// The start of a 16-bit block's source: Intel syntax, in the target's mode.
fn intel_source(facts: &InlineAsm) -> String {
    format!(".intel_syntax noprefix\n{}\n", facts.mode.unwrap_or_default())
}

/// The call lines replacing a run, and the declaration of what they call.
fn block(
    run: &[Call],
    result: Option<&(String, String)>,
    number: usize,
    facts: &InlineAsm,
    assemble: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<(Vec<String>, String), String> {
    let mut operands: Vec<&(String, String)> = Vec::new();
    let mut source = intel_source(facts);
    for call in run {
        let base = operands.len();
        operands.extend(call.operands.iter());
        source.push_str(&renumber(&call.text, base, &operands, &call.operands));
        source.push('\n');
    }
    let globals = operands.iter().filter(|(value, _)| value.starts_with('@')).count();
    if globals != 0 && globals != operands.len() {
        return Err("asm: a block that names both locals and globals is not carried".into());
    }
    let bytes = assemble(&source)?;
    let mut places = Vec::new();
    for (k, _) in operands.iter().enumerate() {
        let want = (PLACE + 4 * k as u32) as u16;
        let found: Vec<usize> = (0..bytes.len().saturating_sub(1))
            .filter(|&at| u16::from_le_bytes([bytes[at], bytes[at + 1]]) == want)
            .collect();
        match found[..] {
            [at] => places.push(at),
            _ => return Err(format!("asm: operand {k} appears {} times in the assembled bytes", found.len())),
        }
    }
    let hex: String = bytes.iter().map(|one| format!("{one:02x}")).collect();
    let pointers = operands.iter().map(|(value, _)| format!("ptr {value}")).collect::<Vec<_>>().join(", ");
    let types = operands.iter().map(|_| "ptr").collect::<Vec<_>>().join(", ");
    if globals != 0 {
        let fixups: String = places.iter().map(|at| format!(".f{at}_offset_0")).collect();
        let name = format!("llrm.ia16.asm.{hex}.-.-.-.m{fixups}");
        return Ok((
            vec![format!("  call void @\"{name}\"({pointers})")],
            format!("declare void @\"{name}\"({types})"),
        ));
    }
    let placed: String = places.iter().map(|at| format!(".{at}p0")).collect();
    let name = format!("llrm.ia16.code.{hex}{placed}");
    let declare = format!("declare i32 @\"{name}\"({types})");
    let call = |destination: &str| format!("  {destination}call i32 @\"{name}\"({pointers})");
    let unused = format!("%asm.{number}");
    let lines = match result {
        Some((value, ty)) if ty == "i32" => vec![call(&format!("{value} = "))],
        Some((value, ty)) if ty == "i16" => {
            vec![call(&format!("{unused} = ")), format!("  {value} = trunc i32 {unused} to i16")]
        }
        Some((_, ty)) => return Err(format!("asm: a result of type {ty} is not carried")),
        None => vec![call(&format!("{unused} = "))],
    };
    Ok((lines, declare))
}

/// `text` with `$n` (n among this call's operands) replaced by the placeholder
/// of operand `base + n`.
fn renumber(
    text: &str,
    base: usize,
    all: &[&(String, String)],
    own: &[(String, String)],
) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '$' && chars.get(at + 1) == Some(&'$') {
            at += 2;
        } else if chars[at] == '$' && chars.get(at + 1).is_some_and(char::is_ascii_digit) {
            let mut end = at + 1;
            while chars.get(end).is_some_and(char::is_ascii_digit) {
                end += 1;
            }
            let n: usize = chars[at + 1..end].iter().collect::<String>().parse().unwrap_or(0);
            let k = base + n;
            let displacement = PLACE + 4 * k as u32;
            let _ = (all, own);
            out.push_str(&if all[k].0.starts_with('@') {
                format!("[{displacement:#x}]")
            } else {
                format!("[bp+{displacement:#x}]")
            });
            at = end;
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QuickrBasic's exec.c keeps a SINGLE apart with `__asm__("" : "+r"(p))`.
    /// A bitcast in its place let the optimizer fold through it (a constant
    /// input came out the constant); the block's call is as opaque as the asm,
    /// and keeps its attribute groups.
    #[test]
    fn an_empty_asm_whose_output_is_tied_to_an_input_is_an_opaque_block() {
        let line = "  %4 = tail call float asm \"\", \"=r,0,~{dirflag},~{fpsr},~{flags}\"(float %3) #1, !srcloc !5\n";
        let out = with_empty_asm_hidden(line).unwrap();
        assert_eq!(
            out,
            "  %4 = call float @\"llrm.asm..tie0.tie0.-.n\"(float %3) #1\ndeclare float @\"llrm.asm..tie0.tie0.-.n\"(float)\n"
        );
        let int = "  %1 = tail call i32 asm \"\", \"=r,0\"(i32 12) #1\n";
        let both = with_empty_asm_hidden(&format!("{line}{int}")).unwrap();
        assert!(both.contains("call i32 @\"llrm.asm..tie0.tie0.-.n.s1\"(i32 12) #1"), "{both}");
        let untied = "  %4 = tail call i32 asm \"\", \"=r\"() #1\n";
        assert!(with_empty_asm_hidden(untied).unwrap_err().contains("tied to no input"), "untied");
        let float_class = "  %4 = tail call float asm \"\", \"=f,0\"(float %3) #1\n";
        assert!(with_empty_asm_hidden(float_class).unwrap_err().contains("general register"), "=f");
    }

    /// Under `-ffast-math` clang flags an asm call that returns a float (`tail
    /// call fast x86_fp80 asm ...`); the declaration took `fast` as its type
    /// and the program was refused ("expected a type, found `fast`").
    #[test]
    fn the_fast_math_flags_of_an_asm_call_stay_on_the_call() {
        assert_eq!(flags_and_type("fast x86_fp80"), ("fast ".to_owned(), "x86_fp80".to_owned()));
        assert_eq!(
            flags_and_type("nnan ninf { double, i32 }"),
            ("nnan ninf ".to_owned(), "{ double, i32 }".to_owned())
        );
        assert_eq!(flags_and_type("void"), (String::new(), "void".to_owned()));
        let ir = "  %r = call fast double asm sideeffect \"\", \"=r,0\"(double %x)\n";
        let text = with_empty_asm_hidden(ir).unwrap();
        assert!(text.contains("= call fast double @"), "{text}");
        assert!(text.contains("declare double @"), "{text}");
    }

    /// x86_16's clang writes `call addrspace(0) void asm`: the return text went
    /// into the declaration, `declare addrspace(0) void @...`, which llrm-llc
    /// does not parse (every x86_16 barrier failed to compile after #11011).
    #[test]
    fn an_empty_asm_call_in_an_address_space_declares_without_it() {
        let line = "  tail call addrspace(0) void asm sideeffect \"\", \"~{memory}\"() #1, !srcloc !11\n";
        let out = with_empty_asm_hidden(line).unwrap();
        assert!(!out.contains("addrspace"), "{out}");
        assert!(out.contains("declare void @\""), "{out}");
        let kept = "  %1 = tail call ptr addrspace(1) asm \"\", \"=r,0\"(ptr addrspace(1) %0) #1\n";
        assert!(
            with_empty_asm_hidden(kept).unwrap().contains("declare ptr addrspace(1) @"),
            "the type's own addrspace stays"
        );
    }

    /// The registers an asm constraint may name come from the target's `@asm`
    /// line: the whole-value ones, not the frame, the stack, a high byte or a
    /// segment register.
    #[test]
    fn a_register_constraint_names_what_the_target_description_lists() {
        let asm = llrm_target::registers::asm_names(&m16().registers);
        for name in ["ax", "dl", "esi", "edi", "bx"] {
            assert_eq!(register_name(name, &asm), Ok(name));
        }
        for name in ["bp", "sp", "ah", "ds", "xmm0", ""] {
            assert!(register_name(name, &asm).unwrap_err().contains("not carried"), "{name}");
        }
        assert_eq!(asm.len(), 16);
    }

    pub(super) fn m16() -> InlineAsm {
        crate::inline_asm_facts("x86-m16").expect("m16 takes inline asm")
    }

    fn fake(source: &str) -> Result<Vec<u8>, String> {
        assert!(source.contains("[bp+0x7001]") || source.contains("[0x7001]"), "{source}");
        Ok(vec![0x89, 0xa6, 0x01, 0x70, 0xc3])
    }

    #[test]
    fn an_empty_asm_with_non_memory_operands_is_a_block_of_no_instruction() {
        // pr56866: `asm volatile ("" : : "g" (array))` refused with "an operand
        // that is not a memory place"; then dropped, which lost the barrier: a
        // block of no bytes that keeps its operand and its memory clobber
        let ir = "define i32 @f() {\n  %1 = alloca [4 x i32]\n  call void asm sideeffect \"\", \"imr,~{memory}\"(ptr %1) #1, !srcloc !6\n  ret i32 0\n}\n";
        let out = translate(ir, &m16(), &mut fake).unwrap();
        assert!(
            out.contains("call void @\"llrm.asm..-.-.-.m\"(ptr %1)")
                && out.contains("declare void @\"llrm.asm..-.-.-.m\"(ptr)"),
            "{out}"
        );
        assert!(!out.contains(" asm sideeffect "), "{out}");
    }

    #[test]
    fn a_local_operand_is_a_frame_place_of_inline_code() {
        let ir = "define i32 @f() {\n  %1 = alloca i16\n  call void asm sideeffect inteldialect \"mov word ptr $0, sp\", \"=*m\"(ptr elementtype(i16) %1)\n  %2 = load i32, ptr %9, align 2\n  ret i32 %2\n}\n";
        let out = translate(ir, &m16(), &mut fake).unwrap();
        assert!(out.contains("%2 = call i32 @\"llrm.ia16.code.89a60170c3.2p0\"(ptr %1)"), "{out}");
        assert!(
            out.contains("ret i32 %2")
                && out.contains("declare i32 @\"llrm.ia16.code.89a60170c3.2p0\"(ptr)")
                && !out.contains("load"),
            "{out}"
        );
    }

    /// `cli` in two functions was "defined twice" at m16 and compiled at no
    /// level: each block was declared, whether or not an equal one was. Their
    /// unread results still have names of their own.
    #[test]
    fn a_block_two_functions_share_is_declared_once() {
        let f = |name: &str| {
            format!(
                "define void @{name}() {{\n  call void asm sideeffect inteldialect \"cli\", \"~{{memory}}\"()\n  ret void\n}}\n"
            )
        };
        let out = translate(&(f("a") + &f("b")), &m16(), &mut |_| Ok(vec![0xfa])).unwrap();
        assert_eq!(out.matches("declare i32 @\"llrm.ia16.code.fa\"()").count(), 1, "{out}");
        assert!(out.contains("%asm.0 = call") && out.contains("%asm.1 = call"), "{out}");
    }

    /// `return x;` after a block was taken for Borland's register return: the
    /// load was dropped, so `-O0` answered AX, and a `double` was refused
    /// (a corpus unit).
    #[test]
    fn a_variable_returned_after_a_block_is_still_loaded() {
        let block =
            "  call void asm sideeffect inteldialect \"mov word ptr $0, sp\", \"=*m\"(ptr elementtype(i32) %1)\n";
        for (before, slot) in [("", "%1"), ("  store i32 7, ptr %3, align 2\n", "%3"), ("", "@kept")] {
            let ir = format!(
                "define i32 @f() {{\n  %1 = alloca i32\n  %3 = alloca i32\n{before}{block}  %2 = load i32, ptr {slot}, align 2\n  ret i32 %2\n}}\n"
            );
            let out = translate(&ir, &m16(), &mut fake).unwrap();
            assert!(out.contains(&format!("%2 = load i32, ptr {slot}")), "{slot}: {out}");
        }
    }

    #[test]
    fn a_global_operand_is_a_symbol_fixup_of_inline_asm() {
        let ir = "define void @g() {\n  call void asm sideeffect inteldialect \"mov $0, sp\", \"=*m\"(ptr elementtype(i16) @sp_now) #1, !srcloc !3\n  ret void\n}\n";
        let out = translate(ir, &m16(), &mut fake).unwrap();
        assert!(out.contains("call void @\"llrm.ia16.asm.89a60170c3.-.-.-.m.f2_offset_0\"(ptr @sp_now)"), "{out}");
    }

    #[test]
    fn adjacent_calls_are_one_block_with_operands_numbered_across_them() {
        let ir = "  call void asm sideeffect \"push ebx\", \"~{esp}\"()\n  call void asm sideeffect inteldialect \"mov $0, ax\", \"=*m\"(ptr elementtype(i16) %7)\n";
        let mut seen = String::new();
        let mut record = |source: &str| {
            seen = source.to_owned();
            fake(source)
        };
        translate(ir, &m16(), &mut record).unwrap();
        assert!(seen.contains("push ebx\n") && seen.contains("mov [bp+0x7001], ax"), "{seen}");
    }
}

#[cfg(test)]
mod register_tests {
    use super::*;

    /// `#pragma aux split = "cwd" "idiv cx" parm [ax] [cx] value [dx ax]` came
    /// out of clang as an asm call with registers
    /// and was dropped ("a block that answers a value is not carried"); it is
    /// now the register-declared block.
    #[test]
    fn a_call_with_registers_is_a_register_declared_block() {
        let ir = "  %2 = call addrspace(0) { i16, i16, i16 } asm sideeffect inteldialect \"cwd\\0Aidiv cx\\0A\", \"={dx},={ax},={cx},{ax},{cx},~{memory}\"(i16 %0, i16 %1)\n";
        let out = translate(ir, &super::tests::m16(), &mut |source: &str| {
            assert!(source.contains("cwd\nidiv cx"), "{source}");
            Ok(vec![0x99, 0xf7, 0xf9])
        })
        .unwrap();
        let name = "llrm.ia16.asm.99f7f9.ax_cx.dx_ax_cx.-.m";
        assert!(out.contains(&format!("%2 = call {{ i16, i16, i16 }} @\"{name}\"(i16 %0, i16 %1)")), "{out}");
        assert!(out.contains(&format!("declare {{ i16, i16, i16 }} @\"{name}\"(i16, i16)")), "{out}");
        assert!(llrm_mir::intrinsics::asm(name).is_some());
    }

    #[test]
    fn a_byte_register_keeps_its_width_in_the_name() {
        let ir = "  %2 = call addrspace(0) i8 asm sideeffect inteldialect \"add al,bl\\0A\", \"={al},{al},{bl},~{memory}\"(i8 %0, i8 %1)\n";
        let out = translate(ir, &super::tests::m16(), &mut |_| Ok(vec![0x00, 0xd8])).unwrap();
        assert!(out.contains("llrm.ia16.asm.00d8.al_bl.al.-.m"), "{out}");
    }
}

/// A multi-alternative constraint (`rm`, `g`, `imr`) reduced to the one
/// alternative the block takes (`ComputeConstraintToUse`): a direct operand
/// with a register alternative is a register, as LLVM prefers the register
/// class; an indirect one (`=*imr`, clang's form of an output it keeps in
/// memory) is the memory operand, its address in a register.
fn register_alternative(item: &str) -> Option<String> {
    let letters = item.trim_start_matches(['=', '*']);
    let prefix = &item[..item.len() - letters.len()];
    let alternatives = letters.len() > 1 || letters == "g";
    if !alternatives || !letters.bytes().all(|one| b"rmgiqn".contains(&one)) {
        return None;
    }
    if prefix.contains('*') {
        return letters.bytes().any(|one| matches!(one, b'm' | b'g')).then(|| format!("{prefix}m"));
    }
    letters.bytes().any(|one| matches!(one, b'r' | b'g' | b'q')).then(|| format!("{prefix}r"))
}

#[cfg(test)]
mod a64_tests {
    use super::*;

    fn run(ir: &str) -> (Result<String, String>, String) {
        let mut seen = String::new();
        let facts = crate::inline_asm_facts("arm64").expect("arm64 takes inline asm");
        let out = translate_flat(ir, facts, &mut |source: &str| {
            seen.push_str(source);
            Ok(vec![0x20, 0x08, 0xc2, 0x9a])
        });
        (out, seen)
    }

    /// A `udiv`/`msub` block with an early-clobber output was refused
    /// ("expected a constant, found asm") by the backend: each operand takes a
    /// register of its own from x9.., and the block is one `llrm.a64.asm.*`.
    #[test]
    fn an_arm64_block_takes_registers_of_the_pool_for_its_operands() {
        let ir = "  %4 = call { i64, i64 } asm \"udiv $0, $2, $3\\0A\\09msub $1, $0, $3, $2\", \"=&r,=r,r,r\"(i64 %0, i64 %1)\n";
        let (out, seen) = run(ir);
        assert_eq!(seen, "udiv x9, x11, x12\n\tmsub x10, x9, x12, x11\n", "{seen}");
        let out = out.unwrap();
        assert!(out.contains("%4 = call { i64, i64 } @\"llrm.a64.asm."), "{out}");
        assert!(out.contains("(i64 %0, i64 %1)") && !out.contains(" asm "), "{out}");
    }

    /// `${0:w}` is the 32-bit view and the type picks the view of a bare `$0`:
    /// an `i32` is `w`, a `double` `d`.
    #[test]
    fn an_arm64_operand_modifier_and_type_pick_the_view() {
        let (_, seen) = run("  %2 = call i32 asm \"rev ${0:w}, ${1:x}\", \"=r,r\"(i32 %0)\n");
        assert_eq!(seen, "rev w9, x10\n");
        let (_, seen) = run("  %2 = call double asm \"fsqrt $0, $1\", \"=w,w\"(double %0)\n");
        assert_eq!(seen, "fsqrt d16, d17\n");
        let (_, seen) = run("  %2 = call double asm \"fsqrt ${0:s}, ${1:q}\", \"=w,w\"(double %0)\n");
        assert_eq!(seen, "fsqrt s16, q17\n");
    }

    /// A memory output is an address in a register, `$0` the bracketed
    /// register; a register list's braces are text, not a dialect alternative.
    #[test]
    fn an_arm64_memory_operand_is_a_bracketed_address_register() {
        let ir = "  call void asm sideeffect \"str ${1:w}, $0\", \"=*m,r\"(ptr elementtype(i32) %0, i32 %1)\n";
        assert_eq!(run(ir).1, "str w10, [x9]\n");
        let list = "  call void asm sideeffect \"ld1 {v0.4s}, [$0]\", \"r,~{v0},~{memory}\"(ptr %0)\n";
        assert_eq!(run(list).1, "ld1 {v0.4s}, [x9]\n");
    }

    /// A pool of x9..x15: an eighth register operand is a named error, as is a
    /// constraint of another class, a type of no view and an unknown modifier.
    #[test]
    fn an_arm64_block_past_the_pool_or_of_an_unsupported_kind_is_refused_by_name() {
        let many = "  call void asm sideeffect \"nop\", \"r,r,r,r,r,r,r,r\"(i64 %0, i64 %1, i64 %2, i64 %3, i64 %4, i64 %5, i64 %6, i64 %7)\n";
        assert!(run(many).0.unwrap_err().contains("no register left"), "pool");
        let class = "  call void asm sideeffect \"nop\", \"x\"(i32 %0)\n";
        assert!(run(class).0.unwrap_err().contains("constraint x is not carried"), "class");
        let vector = "  call void asm sideeffect \"nop\", \"r\"(<4 x i32> %0)\n";
        assert!(run(vector).0.unwrap_err().contains("is not carried"), "type");
        let modifier = "  call void asm sideeffect \"mov ${0:z}, #0\", \"r\"(i32 %0)\n";
        assert!(run(modifier).0.unwrap_err().contains("modifier z is not carried"), "modifier");
    }
}

/// The comma-separated items of an LLVM constraint string. An asm block with
/// no operands and no clobbers has the empty string (aarch64's `nop` has no
/// `~{dirflag}`), which has no items: `split` made it one empty item, refused
/// as "constraint  is not carried".
fn constraint_items(constraints: &str) -> impl Iterator<Item = &str> {
    constraints.split(',').filter(|one| !one.is_empty())
}
