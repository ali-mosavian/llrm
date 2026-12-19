//! A static m68k Linux executable: ELF32 big-endian `ET_EXEC`, one `PT_LOAD`
//! segment holding the code, with a symbol table so `llvm-objdump` names it.
//!
//! The functions are encoded by [`crate::encode`] and linked here: labels and
//! function names get their addresses, then every fixup (absolute 16/32 and
//! pc-relative 8/16/32, see `encode.rs`) is resolved in place. An undefined
//! symbol is an error.
//!
//! DEVIATE: spike-local, beside no object-writer trait. Reason:
//! the object refactor (`ObjectTarget`, `FixupKind`, `AsmBackend`) is not on
//! this branch; the fixup kinds above map onto it. Exit: the refactor landing.

use llrm_support::hash::HashMap;

use crate::compile::Item;
use crate::dagisel::enc::encoding;
use crate::encode::{Encoded, encode_final};
use crate::mc::{Inst, Operand};
use crate::reg;

/// Where the segment is loaded.
const BASE: u32 = 0x80000000;
const EHDR: u32 = 52;
const PHDR: u32 = 32;
const EM_68K: u16 = 4;

fn inst(
    opcode: &'static str,
    operands: Vec<Operand>,
) -> Item {
    Item::Inst(Inst { opcode, operands })
}

/// Push `args` (last first), call `callee` and pop them; the result is in `d0`.
pub fn call(
    callee: &str,
    args: &[i64],
) -> Vec<Item> {
    let mut out = Vec::new();
    for arg in args.iter().rev() {
        out.push(inst("MOV32ei", vec![Operand::Reg(reg::SP), Operand::Imm(*arg)]));
    }
    out.push(inst("CALLb", vec![Operand::Symbol(callee.to_owned(), 0)]));
    if !args.is_empty() {
        out.push(inst(
            "ADD32ai",
            vec![Operand::Reg(reg::SP), Operand::Reg(reg::SP), Operand::Imm(4 * args.len() as i64)],
        ));
    }
    out
}

/// `_start` for Linux: [`call`], then exit with the result as the status
/// (`exit` is m68k syscall 1: `d0` the number, `d1` the status, `trap #0`).
pub fn start(
    callee: &str,
    args: &[i64],
) -> Vec<Item> {
    let mut out = vec![Item::Label("_start".to_owned())];
    out.extend(call(callee, args));
    out.push(inst("MOV32rr", vec![Operand::Reg(reg::D1), Operand::Reg(reg::D0)]));
    out.push(inst("MOVQ", vec![Operand::Reg(reg::D0), Operand::Imm(1)]));
    out.push(inst("TRAP", vec![Operand::Imm(0)]));
    out
}

/// A one-instruction item.
pub fn item(
    opcode: &'static str,
    operands: Vec<Operand>,
) -> Item {
    inst(opcode, operands)
}

fn put(
    out: &mut Vec<u8>,
    value: u64,
    bytes: usize,
) {
    out.extend_from_slice(&value.to_be_bytes()[8 - bytes..]);
}

/// Writes `value` big-endian into `size` bytes at `at`, or says it does not
/// fit.
fn patch(
    code: &mut [u8],
    at: usize,
    size: u8,
    value: i64,
    signed: bool,
) -> Result<(), String> {
    let bits = 8 * u32::from(size);
    let fits = if signed {
        value >= -(1i64 << (bits - 1)) && value < (1i64 << (bits - 1))
    } else {
        value >= -(1i64 << (bits - 1)) && value < (1i64 << bits)
    };
    if !fits {
        return Err(format!("{value} does not fit {size} bytes at {at}"));
    }
    code[at..at + size as usize].copy_from_slice(&(value as u64).to_be_bytes()[8 - size as usize..]);
    Ok(())
}

/// Writes `bytes` as an executable file (`qemu-m68k` exits 1, silently, on a
/// file without the execute bit).
pub fn write_executable(
    path: &std::path::Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    std::fs::write(path, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Code placed at a base address.
pub struct Assembled {
    pub code: Vec<u8>,
    /// The address of each label, in order.
    pub labels: Vec<(String, u32)>,
    /// The offsets of the absolute 32-bit fixups: where a loader that moves
    /// the code adds its base (Atari relocations, Amiga `HUNK_RELOC32`).
    pub absolute: Vec<usize>,
}

/// `getRelaxedOpcodeBranch`: the 16-bit form of an 8-bit branch.
pub(crate) fn relaxed(opcode: &str) -> Option<&'static str> {
    let wide = format!("{}16", opcode.strip_suffix('8')?);
    encoding(&wide).map(|(name, ..)| *name)
}

/// `getRelaxedOpcodeBranch`: the 32-bit form of a 16-bit branch (68020 and
/// later only: the 68000 has none).
pub(crate) fn relaxed_long(opcode: &str) -> Option<&'static str> {
    let wide = format!("{}32", opcode.strip_suffix("16")?);
    encoding(&wide).map(|(name, ..)| *name)
}

/// The next wider form of a branch: 8 -> 16, and 16 -> 32 where
/// `long_branches`.
pub(crate) fn relax_step(
    opcode: &str,
    long_branches: bool,
) -> Option<&'static str> {
    relaxed(opcode).or_else(|| long_branches.then(|| relaxed_long(opcode)).flatten())
}

/// The far form of a 16-bit branch where the CPU has no 32-bit one (the
/// 68000): the same transfer through `jmp`/`jsr (xxx).l`, an absolute 32-bit
/// address (gas `jbra`, `jbsr`, `jbcc`). A conditional branch becomes the
/// opposite condition over the jump. `skip` names the label after it. `None`
/// for anything else, or a target with an addend.
///
/// DEVIATE M68K-FAR-BRANCH: the pin's `MCAssembler` relax loop has no 16 -> 32
/// step on the 68000 (`fixupNeedsRelaxationAdvanced` is unreachable); gas
/// does. Owner: m68k backend; exit 2026-12-22 (the pin adds a far form).
pub(crate) fn far_branch(
    inst: &Inst,
    skip: String,
) -> Option<Vec<Item>> {
    let [Operand::Symbol(target, 0)] = &inst.operands[..] else { return None };
    let jump = |opcode: u8| vec![Item::Bytes(vec![0x4E, opcode]), Item::Table(vec![target.clone()])];
    let condition = inst.opcode.strip_prefix('B')?.strip_suffix("16")?;
    match condition {
        "RA" => Some(jump(0xF9)),
        "SR" => Some(jump(0xB9)),
        _ => {
            let opposite = match condition {
                "cc" => "Bcs8",
                "cs" => "Bcc8",
                "eq" => "Bne8",
                "ne" => "Beq8",
                "ge" => "Blt8",
                "lt" => "Bge8",
                "gt" => "Ble8",
                "le" => "Bgt8",
                "hi" => "Bls8",
                "ls" => "Bhi8",
                "mi" => "Bpl8",
                "pl" => "Bmi8",
                "vc" => "Bvs8",
                "vs" => "Bvc8",
                _ => return None,
            };
            let mut items = vec![inst_item(opposite, vec![Operand::Symbol(skip.clone(), 0)])];
            items.extend(jump(0xF9));
            items.push(Item::Label(skip));
            Some(items)
        }
    }
}

/// The absolute-long twin of an instruction with a `(d16,%pc)` operand
/// (`q`, the pin's `PCD` mode): the same operation on `(xxx).l` (`b`), which
/// has no reach to run out of. `None` where no twin exists.
pub(crate) fn absolute_twin(opcode: &str) -> Option<&'static str> {
    let twin = format!("{}b", opcode.strip_suffix('q')?);
    encoding(&twin).map(|(name, ..)| *name)
}

fn inst_item(
    opcode: &'static str,
    operands: Vec<Operand>,
) -> Item {
    Item::Inst(Inst { opcode, operands })
}

/// A `bra` to a label the items define starts as the 8-bit branch, which the
/// layout widens where the displacement needs it, as gas does for a symbol of
/// its own section (`MCAssembler::relaxInstruction`). `TCRETURNq` expands to
/// the 16-bit form because the callee may be another object's.
pub(crate) fn tail_jumps_narrowed(items: &[Item]) -> Vec<Item> {
    use crate::mc::Operand;
    let defined: llrm_support::hash::HashSet<&str> =
        items.iter().filter_map(|item| if let Item::Label(name) = item { Some(name.as_str()) } else { None }).collect();
    items
        .iter()
        .map(|item| match item {
            Item::Inst(inst)
                if inst.opcode == "BRA16"
                    && matches!(
                        &inst.operands[..],
                        [Operand::Symbol(name, 0)] if defined.contains(name.as_str())
                    ) =>
            {
                Item::Inst(crate::mc::Inst { opcode: "BRA8", operands: inst.operands.clone() })
            }
            other => other.clone(),
        })
        .collect()
}

/// The code of `items` placed at `base`, every fixup resolved. A branch whose
/// 8-bit displacement does not fit, or is 0 (which the 8-bit form reads as
/// "16 bits follow"), becomes its 16-bit form and the code is laid out again
/// (`fixupNeedsRelaxationAdvanced`, `relaxInstruction`).
///
/// No 16 -> 32 relaxation here: the images this builds (Atari, Amiga, Mac,
/// the test executable) are 68000, where the pin has no 32-bit branch either
/// (`fixupNeedsRelaxationAdvanced` is unreachable). The ELF path relaxes
/// ([`crate::elf::object_with_branches`]).
pub fn assemble(
    items: &[Item],
    base: u32,
) -> Result<Assembled, String> {
    let mut items = tail_jumps_narrowed(items);
    loop {
        let (assembled, wide) = place(&items, base)?;
        if wide.is_empty() {
            return Ok(assembled);
        }
        for at in wide {
            let Item::Inst(inst) = &mut items[at] else { continue };
            inst.opcode = relaxed(inst.opcode).ok_or_else(|| format!("{} cannot be relaxed", inst.opcode))?;
        }
    }
}

/// One layout of `items`: the placed code, or the items whose 8-bit branch
/// needs the 16-bit form.
fn place(
    items: &[Item],
    base: u32,
) -> Result<(Assembled, Vec<usize>), String> {
    let mut code = Vec::new();
    let mut symbols: HashMap<&str, u32> = HashMap::default();
    let mut order: Vec<&str> = Vec::new();
    let mut pending: Vec<(usize, usize, Encoded)> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match item {
            Item::Label(name) => {
                if symbols.insert(name, base + code.len() as u32).is_some() {
                    return Err(format!("{name} is defined twice"));
                }
                order.push(name);
            }
            Item::Bytes(bytes) => code.extend_from_slice(bytes),
            Item::Table(labels) => {
                let encoded = crate::encode::table(labels);
                pending.push((code.len(), index, encoded.clone()));
                code.extend_from_slice(&encoded.bytes);
            }
            Item::WordTable(labels) => {
                let encoded = crate::encode::word_table(labels);
                pending.push((code.len(), index, encoded.clone()));
                code.extend_from_slice(&encoded.bytes);
            }
            Item::Loc(_) => {}
            Item::Inst(one) => {
                let encoded = encode_final(one)?;
                pending.push((code.len(), index, encoded.clone()));
                code.extend_from_slice(&encoded.bytes);
            }
        }
    }
    let value_of = |start: usize, fixup: &crate::encode::Fixup| -> Result<i64, String> {
        let target = *symbols.get(fixup.symbol.as_str()).ok_or_else(|| format!("undefined symbol {}", fixup.symbol))?;
        let at = start + fixup.offset;
        Ok(i64::from(target) + fixup.addend - if fixup.pc_rel { i64::from(base) + at as i64 } else { 0 })
    };
    let mut wide = Vec::new();
    for (start, index, encoded) in &pending {
        for fixup in &encoded.fixups {
            if fixup.pc_rel && fixup.size == 1 {
                let value = value_of(*start, fixup)?;
                if !(-128..128).contains(&value) || value == 0 {
                    wide.push(*index);
                }
            }
        }
    }
    if !wide.is_empty() {
        let placeholder = Assembled { code: Vec::new(), labels: Vec::new(), absolute: Vec::new() };
        return Ok((placeholder, wide));
    }
    let mut absolute = Vec::new();
    for (start, _, encoded) in &pending {
        for fixup in &encoded.fixups {
            if !fixup.pc_rel && fixup.size == 4 {
                absolute.push(start + fixup.offset);
            }
            let value = value_of(*start, fixup)?;
            patch(&mut code, start + fixup.offset, fixup.size, value, fixup.pc_rel)?;
        }
    }
    let labels = order.into_iter().map(|name| (name.to_owned(), symbols[name])).collect();
    Ok((Assembled { code, labels, absolute }, wide))
}

/// The executable, entered at `_start`, which `items` must define. Function
/// labels (those without a leading `.`) become symbols.
pub fn executable(items: &[Item]) -> Result<Vec<u8>, String> {
    let text_at = BASE + EHDR + PHDR;
    let Assembled { code, labels, .. } = assemble(items, text_at)?;
    let symbols: HashMap<&str, u32> = labels.iter().map(|(name, at)| (name.as_str(), *at)).collect();
    let order: Vec<&str> = labels.iter().map(|(name, _)| name.as_str()).collect();
    let entry = *symbols.get("_start").ok_or("no _start")?;

    // .strtab and .symtab: a null symbol, then each function
    let mut strtab = vec![0u8];
    let mut symtab = vec![0u8; 16];
    let functions: Vec<&str> = order.iter().copied().filter(|name| !name.starts_with('.')).collect();
    for (at, name) in functions.iter().enumerate() {
        let end = functions.get(at + 1).map_or(text_at + code.len() as u32, |next| symbols[next]);
        put(&mut symtab, strtab.len() as u64, 4);
        strtab.extend_from_slice(name.as_bytes());
        strtab.push(0);
        put(&mut symtab, u64::from(symbols[name]), 4);
        put(&mut symtab, u64::from(end - symbols[name]), 4);
        symtab.push(0x12); // GLOBAL FUNC
        symtab.push(0);
        put(&mut symtab, 1, 2); // .text
    }
    let shstrtab = b"\0.text\0.symtab\0.strtab\0.shstrtab\0".to_vec();
    let (text_name, symtab_name, strtab_name, shstrtab_name) = (1u32, 7, 15, 23);

    let text_off = EHDR + PHDR;
    let symtab_off = text_off + code.len() as u32;
    let strtab_off = symtab_off + symtab.len() as u32;
    let shstrtab_off = strtab_off + strtab.len() as u32;
    let shdrs_off = (shstrtab_off + shstrtab.len() as u32 + 3) & !3;

    let mut out = Vec::new();
    out.extend_from_slice(&[0x7f, b'E', b'L', b'F', 1, 2, 1, 0]);
    out.extend_from_slice(&[0; 8]);
    put(&mut out, 2, 2); // ET_EXEC
    put(&mut out, u64::from(EM_68K), 2);
    put(&mut out, 1, 4);
    put(&mut out, u64::from(entry), 4);
    put(&mut out, u64::from(EHDR), 4); // phoff
    put(&mut out, u64::from(shdrs_off), 4);
    put(&mut out, 0, 4); // flags
    put(&mut out, u64::from(EHDR), 2);
    put(&mut out, u64::from(PHDR), 2);
    put(&mut out, 1, 2);
    put(&mut out, 40, 2); // shentsize
    put(&mut out, 5, 2);
    put(&mut out, 4, 2); // shstrndx
    // PT_LOAD, R+W+X (data rides in the segment), the file from its start
    let filesz = text_off + code.len() as u32;
    for word in [1u32, 0, BASE, BASE, filesz, filesz, 7, 0x1000] {
        put(&mut out, u64::from(word), 4);
    }
    out.extend_from_slice(&code);
    out.extend_from_slice(&symtab);
    out.extend_from_slice(&strtab);
    out.extend_from_slice(&shstrtab);
    out.resize(shdrs_off as usize, 0);
    let section = |out: &mut Vec<u8>,
                   name: u32,
                   kind: u32,
                   flags: u32,
                   addr: u32,
                   off: u32,
                   size: u32,
                   link: u32,
                   info: u32,
                   align: u32,
                   entsize: u32| {
        for word in [name, kind, flags, addr, off, size, link, info, align, entsize] {
            put(out, u64::from(word), 4);
        }
    };
    section(&mut out, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    section(&mut out, text_name, 1, 6, text_at, text_off, code.len() as u32, 0, 0, 2, 0);
    section(&mut out, symtab_name, 2, 0, 0, symtab_off, symtab.len() as u32, 3, 1, 4, 16);
    section(&mut out, strtab_name, 3, 0, 0, strtab_off, strtab.len() as u32, 0, 0, 1, 0);
    section(&mut out, shstrtab_name, 3, 0, 0, shstrtab_off, shstrtab.len() as u32, 0, 0, 1, 0);
    Ok(out)
}
