//! A pointer sum that only addresses read is added in an address register:
//! `movea.l sym,%a1; adda.l (68,%a0),%a1; lea (30,%a1),%a1` in place of the
//! adds in a data register and the `movea.l %d1,%a1` at the use.
//!
//! # How it works
//! [`address_webs`] runs on the function before allocation, where every value
//! has one definition. A register is in a web when its definition is a copy,
//! a phi, a load, or an add that has an address-register twin (the register
//! and memory forms, [`crate::dagisel::adda32`], and `addq`/`lea`/`adda` of
//! an immediate), and every use is an address, an operand of either class, a
//! copy or phi into another register of a web, or the tied input of an add
//! whose result is in a web. A web that holds an add of a register or of
//! memory (the forms [`crate::addrarith::address_adds`] has no copy to see)
//! and has an address use becomes address registers whole: the adds take their
//! twins, and a tied input that is not already an address register is one
//! (its load a `movea`) or is copied to one. The twins leave the codes alone,
//! so a web with an instruction whose codes a later one reads stays in data
//! registers. Only in the wide run, which the trial keeps where it is cheaper.
//!
//! # See also
//! gcc's `regclass`, which picks a pseudo's class by the cost of its uses.

use llrm_spike_mf::{Inst, Kind, Operand, Reg};

use crate::addrarith::{Use, cheapest, codes_unread, selection_class, uses_by_register};
use crate::dagisel::hooks::Cpu;
use crate::dagisel::local;
use crate::mfunc::{Class, MFunction, op_inst, operand_class};

/// The address-register twin of an add of a register or of memory.
fn twin(name: &str) -> Option<&'static str> {
    match name {
        "ADD32dr" | "ADD32dd" => Some("ADD32ar"),
        "ADD32dp" => Some("ADD32ap"),
        "ADD32dq" => Some("ADD32aq"),
        _ => None,
    }
}

/// The signed step of an add of an immediate.
fn step(
    name: &str,
    value: i64,
) -> Option<i64> {
    match name {
        "ADD32di" | "ADDQ32di" => Some(value),
        "SUB32di" | "SUBQ32di" => Some(-value),
        _ => None,
    }
}

/// What defines a register of a web.
#[derive(Clone, Copy, PartialEq)]
enum Def {
    Copy,
    Phi,
    /// A load or a symbol: its register may be either class.
    Load,
    /// An add of a register or of memory.
    Anchor,
    /// An add of an immediate.
    Step,
}

/// The one definition of a register: what it is, its block and place.
type Site = (Def, usize, usize);

/// The result `d` and tied input `x` of an add that has an address twin, and
/// which kind of add it is.
fn tied_input(inst: &Inst) -> Option<(u32, u32, Def)> {
    let (Kind::Op(name), [Operand::Def(Reg::Virt(d)), Operand::Use(Reg::Virt(x)), rest @ ..]) =
        (&inst.kind, &inst.operands[..])
    else {
        return None;
    };
    let alone = !rest.iter().any(|one| matches!(one, Operand::Use(Reg::Virt(u)) if u == x || u == d));
    match rest {
        [Operand::Imm(k)] if step(name, *k).is_some() && x != d => Some((*d, *x, Def::Step)),
        _ if twin(name).is_some() && alone && x != d => Some((*d, *x, Def::Anchor)),
        _ => None,
    }
}

/// The registers of `function` that are address registers whole, and how many
/// changed.
pub fn address_webs(
    function: &mut MFunction,
    cpu: Cpu,
    size: bool,
) -> usize {
    let uses = uses_by_register(function, false, true);
    let count = function.classes.len();
    let mut site: Vec<Option<Site>> = vec![None; count];
    let mut many = vec![false; count];
    let mut inputs: Vec<Vec<u32>> = vec![Vec::new(); count];
    let mut note = |v: u32, one: Site| {
        many[v as usize] |= site[v as usize].is_some();
        site[v as usize] = Some(one);
    };
    for (b, block) in function.blocks.iter().enumerate() {
        for phi in &block.phis {
            if let Reg::Virt(v) = phi.result {
                note(v, (Def::Phi, b, 0));
            }
        }
        for (at, inst) in block.insts.iter().enumerate() {
            let Some(Operand::Def(Reg::Virt(d))) = inst.operands.first() else { continue };
            if let Some((d, x, kind)) = tied_input(inst) {
                inputs[x as usize].push(d);
                note(d, (kind, b, at));
            } else if inst.kind == Kind::Copy {
                note(*d, (Def::Copy, b, at));
            } else if let Kind::Op(name) = inst.kind
                && operand_class(name, 0) == Some(Class::Xr32)
            {
                note(*d, (Def::Load, b, at));
            }
        }
    }
    let others = |v: usize| uses[v].iter().filter(|one| matches!(one, Use::Other)).count();
    let mut fine: Vec<bool> = (0..count)
        .map(|v| {
            matches!(function.classes[v], Class::Dr32 | Class::Xr32)
                && site[v].is_some()
                && !many[v]
                && others(v) == inputs[v].len()
        })
        .collect();
    loop {
        let mut changed = false;
        for v in 0..count {
            if !fine[v] {
                continue;
            }
            let kept = |to: &u32| fine[*to as usize] || function.classes[*to as usize] == Class::Ar32;
            let stays = uses[v].iter().all(|one| match one {
                Use::Copy(to) | Use::Phi(to) | Use::Step(to, _) => kept(to),
                _ => true,
            }) && inputs[v].iter().all(|d| fine[*d as usize]);
            if !stays {
                fine[v] = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // the webs: registers joined by copies, phis and tied inputs
    let mut root: Vec<usize> = (0..count).collect();
    fn find(
        root: &mut [usize],
        v: usize,
    ) -> usize {
        let mut at = v;
        while root[at] != at {
            root[at] = root[root[at]];
            at = root[at];
        }
        at
    }
    let join = |root: &mut Vec<usize>, a: usize, b: usize| {
        let (a, b) = (find(root, a), find(root, b));
        root[a] = b;
    };
    for v in (0..count).filter(|&v| fine[v]) {
        for one in &uses[v] {
            if let Use::Copy(to) | Use::Phi(to) | Use::Step(to, _) = one
                && fine[*to as usize]
            {
                join(&mut root, v, *to as usize);
            }
        }
        for d in &inputs[v] {
            join(&mut root, v, *d as usize);
        }
    }
    let mut webs: Vec<Vec<usize>> = Vec::new();
    let mut at_root: Vec<Option<usize>> = vec![None; count];
    for v in (0..count).filter(|&v| fine[v]) {
        let top = find(&mut root, v);
        let index = *at_root[top].get_or_insert_with(|| {
            webs.push(Vec::new());
            webs.len() - 1
        });
        webs[index].push(v);
    }
    let mut changed = 0;
    let mut copies: Vec<(usize, usize, Inst)> = Vec::new();
    for members in webs {
        let sites = |v: &usize| site[*v].expect("a definition");
        let anchored = members.iter().any(|v| sites(v).0 == Def::Anchor);
        let addressed = members
            .iter()
            .any(
                |&v| uses[v].iter().any(|one| match one {
                    Use::Address => true,
                    Use::Copy(to) | Use::Phi(to) | Use::Step(to, _) => function.classes[*to as usize] == Class::Ar32,
                    _ => false,
                }),
            );
        // an instruction that sets the codes, or a load whose `move` does,
        // must not have a reader of them after it
        let unread = members
            .iter()
            .all(
                |v| {
                    let (kind, b, at) = sites(v);
                    matches!(kind, Def::Copy | Def::Phi) || codes_unread(&function.blocks[b].insts, at)
                },
            );
        if !anchored || !addressed || !unread {
            continue;
        }
        for &v in &members {
            function.classes[v] = Class::Ar32;
        }
        for &v in &members {
            let (kind, b, at) = sites(&v);
            if matches!(kind, Def::Copy | Def::Phi | Def::Load) {
                continue;
            }
            let inst = &function.blocks[b].insts[at];
            let (d, x, _) = tied_input(inst).expect("an add");
            let Kind::Op(name) = inst.kind else { continue };
            let mut base = Reg::Virt(x);
            if function.classes[x as usize] != Class::Ar32 {
                // a tied input that is not an address register: copied to one
                let fresh = function.classes.len() as u32;
                function.classes.push(Class::Ar32);
                copies.push((b, at, Inst::copy(Reg::Virt(fresh), Reg::Virt(x))));
                base = Reg::Virt(fresh);
            }
            let new = if let Some(twin) = twin(name) {
                let desc = local::code_of(twin).and_then(local::desc).expect("a twin row");
                let mut operands = inst.operands.clone();
                operands[1] = Operand::Use(base);
                op_inst(twin, desc, operands)
            } else {
                let Operand::Imm(k) = inst.operands[2] else { continue };
                let signed = step(name, k).expect("a step");
                let Some(one) = cheapest(signed, selection_class(cpu), size) else { continue };
                let desc = local::code_of(one.opcode).and_then(local::desc).expect("a described row");
                op_inst(one.opcode, desc, (one.operands)(Reg::Virt(d), base, one.value))
            };
            let mut new: Inst = new;
            new.sets_flags = false;
            function.blocks[b].insts[at] = new;
        }
        changed += members.len();
    }
    copies.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
    for (b, at, inst) in copies {
        function.blocks[b].insts.insert(at, inst);
    }
    changed
}
