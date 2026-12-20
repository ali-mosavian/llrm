//! A loaded pointer that mostly addresses memory is loaded into an address
//! register: `movea.l (8,%sp),%a2; move.l %a2,%d1` in place of
//! `move.l (8,%sp),%d1; movea.l %d1,%a2; movea.l %d1,%a0` (a QB module
//! `link_resolve`: 17 copies from data to address registers against gcc's 5).
//!
//! # How it works
//! [`address_loads`] runs after selection, before allocation. A register with
//! one definition, a load, whose uses are mostly addresses and copies into
//! address registers takes the address class; the copies into data registers
//! that remain are `move.l %aN,%dM`, one each. A register an instruction reads
//! in a data register itself stays as it is.
//!
//! # See also
//! gcc's `regclass`, which picks a pseudo's class by the cost of its uses;
//! [`crate::addrweb`], which does the same for a web that holds an add.
//!
//! DEVIATE M68K-AREG-LOAD (owner m68k, exit 2027-01-14): the pin leaves the
//! class to its allocator, which keeps such a pointer in a data register and
//! copies it at each use; gcc's `regclass` takes the address class by the
//! uses' costs. Measured 2026-12-14, QB Os 125 modules: 68000 -358 B, 68020
//! -280 B, 4 modules larger (synth.c `voice` +68 B: address-register pressure
//! adds two spill slots). The +68 B is the allocator reshuffling one 5,400-line
//! function, not address-register pressure: an overlap guard at every limit
//! left it or cost more (docs/working/m68k-areg-load-guard.md, 2026-12-15).
//! Re-measure by 2027-01-07, owner m68k.

use llrm_spike_mf::{Kind, Operand, Reg};

use crate::addrarith::{Use, codes_unread, uses_by_register};
use crate::mfunc::{Class, MFunction, operand_class};

/// How many registers took the address class.
pub fn address_loads(function: &mut MFunction) -> usize {
    let uses = uses_by_register(function, false, true);
    let count = function.classes.len();
    let mut site: Vec<Option<(usize, usize)>> = vec![None; count];
    let mut many = vec![false; count];
    for (b, block) in function.blocks.iter().enumerate() {
        for (at, inst) in block.insts.iter().enumerate() {
            let Some(Operand::Def(Reg::Virt(d))) = inst.operands.first() else { continue };
            many[*d as usize] |= site[*d as usize].is_some();
            site[*d as usize] = match inst.kind {
                Kind::Op(name) if operand_class(name, 0) == Some(Class::Xr32) => Some((b, at)),
                _ => Some((usize::MAX, 0)),
            };
        }
        for phi in &block.phis {
            if let Reg::Virt(v) = phi.result {
                many[v as usize] = true;
            }
        }
    }
    // a register an instruction reads in a data register itself, not as a tied
    // input (two-address copies it)
    let mut in_data = vec![false; count];
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        if let Kind::Op(name) = inst.kind {
            for (index, operand) in inst.operands.iter().enumerate() {
                if let Operand::Use(Reg::Virt(v)) = operand
                    && operand_class(name, index) == Some(Class::Dr32)
                    && !inst.ties.iter().any(|&(_, used)| used == index)
                {
                    in_data[*v as usize] = true;
                }
            }
        }
    }
    let mut changed = 0;
    for v in 0..count {
        let Some((b, at)) = site[v] else { continue };
        if many[v] || in_data[v] || b == usize::MAX || !matches!(function.classes[v], Class::Dr32 | Class::Xr32) {
            continue;
        }
        let (mut address, mut data) = (0, 0);
        for one in &uses[v] {
            match one {
                Use::Address => address += 1,
                Use::Copy(to) => match function.classes[*to as usize] {
                    Class::Ar32 => address += 1,
                    Class::Dr32 => data += 1,
                    _ => {}
                },
                Use::Step(..) | Use::Either => {}
                Use::Phi(_) | Use::Other => data += 1,
            }
        }
        if address >= 2 && address > data && codes_unread(&function.blocks[b].insts, at) {
            function.classes[v] = Class::Ar32;
            changed += 1;
        }
    }
    changed
}
