//! A loaded pointer that mostly addresses memory is loaded into an address
//! register: `movea.l (8,%sp),%a2; move.l %a2,%d1` in place of
//! `move.l (8,%sp),%d1; movea.l %d1,%a2; movea.l %d1,%a0` (QB link.c
//! `link_resolve`: 17 copies from data to address registers against gcc's 5).
//!
//! # How it works
//! [`address_loads`] runs after selection, before allocation. A register with
//! one definition, a load, whose uses are mostly addresses and copies into
//! address registers takes the address class; the copies into data registers
//! that remain are `move.l %aN,%dM`, one each. A register an instruction reads in
//! a data register itself, or a phi joins, stays as it is.
//!
//! # See also
//! gcc's `regclass`, which picks a pseudo's class by the cost of its uses;
//! [`crate::addrweb`], which does the same for a web that holds an add.
//!
//! The pin's `llc` keeps such a pointer in a data register as well, so this is
//! not a deviation: the bar is gcc.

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
    let mut changed = 0;
    for v in 0..count {
        let Some((b, at)) = site[v] else { continue };
        if many[v] || b == usize::MAX || !matches!(function.classes[v], Class::Dr32 | Class::Xr32) {
            continue;
        }
        let (mut address, mut data) = (0usize, 0usize);
        for one in &uses[v] {
            match one {
                Use::Address => address += 1,
                Use::Copy(to) => match function.classes[*to as usize] {
                    Class::Ar32 => address += 1,
                    Class::Dr32 => data += 1,
                    _ => {}
                },
                Use::Step(..) | Use::Either => {}
                // an operand only a data register fills, or a join: stays
                Use::Phi(_) | Use::Other => data = usize::MAX / 2,
            }
        }
        if address >= 2 && address > data && codes_unread(&function.blocks[b].insts, at) {
            function.classes[v] = Class::Ar32;
            changed += 1;
        }
    }
    changed
}
