//! A float variable rounded through a cell lives in that cell.
//!
//! # How it works
//! A value rounded to its type (BASIC's assignment) is stored to a cell and
//! loaded again: `fst [c]; v = fld [c]`. A variable carried round a loop is
//! then a web of values joined by copies (the phi's), and the stack holds it
//! for the whole loop: one `fld` per assignment, and the `fxch` that move it.
//! The cell holds the web's value wherever the web is live, so each read loads
//! the cell instead (`FloatFold` makes that load the reader's memory operand)
//! and the copies and reloads go: `fadd [c]; fstp [c]` per trip.
//!
//! A web is homed when
//!
//! - it has more than one definition (one reload alone is `FloatFold`'s);
//! - each definition of a member is a copy of a member, a reload of the one
//!   cell, or an exact value (`fldz`, `fld1`, a float load no wider than the
//!   cell, or a copy of one), which is stored to the cell where it is made;
//! - the cell has a fixed address, and nothing writes it while a member is
//!   live;
//! - the reloads removed outweigh the reads and stores made, by block
//!   frequency, in the target's clocks (in bytes where code is built for size).
//!
//! The cell holds a value an x87 store wrote, never a signalling NaN, so a read
//! moved to it raises nothing a BASIC handler would see elsewhere.
//!
//! DEVIATE X87-HOME (owner x87, exit 2027-03-13, review 2027-01-14): the pin
//! and gcc keep the rounded value on the stack and reload it after each store
//! (`fstps; flds` per assignment). Reason: m16 -O2 nbody_single ran 36.2% more
//! instructions with BASIC's rounding than without, 23.4% with the
//! accumulators homed.
//!
//! # Example
//! ```text
//!   loop: fld [v]; fmul [x]           loop: fld [v]; fmul [x]
//!         faddp st(1)          =>           fadd [c]
//!         fstp [c]; fld [c]                 fstp [c]
//! ```
//!
//! # Runs
//! After `FloatUnhoist`, before `FloatFold` (which folds the loads it makes).

use std::sync::Arc;

use crate::backend::bodyfacts::_keeps;
use crate::backend::floatalloc::{_float_copy, _loads_memory, _two_values, cell_of, name_is};
use crate::model::ir::{Loc, Mem, Operation};
use crate::model::lir::{Insn, LirBody};
use crate::model::passes::LIRTransform;
use crate::support::hash::{HashMap, HashSet};

pub struct FloatHome<'a> {
    pub cpu: &'a crate::backend::cpu::Profile,
}

impl LIRTransform for FloatHome<'_> {
    fn class_name(&self) -> &'static str {
        "FloatHome"
    }

    fn name(&self) -> &str {
        "floathome"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        let Some(prices) = Prices::of(self.cpu) else { return Ok(body) };
        Ok(homed(&body, &prices).unwrap_or(body))
    }
}

/// The target's clocks for what homing adds and removes, and whether bytes
/// decide.
struct Prices {
    load: i64,
    store: i64,
    /// `(stack, memory)` for add/sub, mul, div.
    arith: [(i64, i64); 3],
    size: bool,
}

impl Prices {
    fn of(cpu: &crate::backend::cpu::Profile) -> Option<Self> {
        let get = |name: &str| cpu.cost(name).ok();
        Some(Self {
            load: get("x87_load")?,
            store: get("x87_store")?,
            arith: [
                (get("x87_add")?, get("x87_add_m")?),
                (get("x87_mul")?, get("x87_mul_m")?),
                (get("x87_div")?, get("x87_div_m")?),
            ],
            size: cpu.size || cpu.min_size,
        })
    }
}

/// Bytes of an x87 instruction naming a frame cell (opcode, mode, a byte or a
/// word of displacement), and of its register form.
const CELL_FORM: i64 = 3;
const REGISTER_FORM: i64 = 2;

/// A reader of the web: `Some(class)` where a memory operand can take the
/// cell (`FloatFold` folds the load into it), none where a load stays.
fn foldable(
    one: &Insn,
    member: impl Fn(u32) -> bool,
) -> Option<usize> {
    let what = one.what.as_ref()?;
    if what.op != Operation::FloatArith || what.sources.iter().any(|arg| matches!(arg, Loc::Mem(_))) {
        return None;
    }
    let (name, left, right) = _two_values(Some(what))?;
    if left.value == right.value || (member(left.value) && member(right.value)) {
        return None;
    }
    match name.as_str() {
        "fadd" | "fsub" => Some(0),
        "fmul" => Some(1),
        "fdiv" => Some(2),
        _ => None,
    }
}

/// Whether `value`, defined by `one`, is exact in a cell of `width` bytes.
fn exact_in(
    one: &Insn,
    width: u32,
) -> bool {
    let Some(what) = one.what.as_ref() else { return false };
    name_is(what, "fldz")
        || name_is(what, "fld1")
        || (_loads_memory(Some(what)) && name_is(what, "fld") && cell_of(one).width <= width)
}

/// The instruction an exact value comes from, through copies that are its
/// only definitions: `fldz`, `fld1` or a float load (`exact_in` checks the
/// width).
fn exact_root(
    body: &LirBody,
    defined: &HashMap<u32, (usize, usize)>,
    defs: &HashMap<u32, usize>,
    value: u32,
) -> Option<(usize, usize)> {
    let mut value = value;
    for _ in 0..8 {
        if defs.get(&value) != Some(&1) {
            return None;
        }
        let &home = defined.get(&value)?;
        let one = &body.blocks[home.0].insns[home.1];
        if let Some((_, source)) = _float_copy(one)
            && one.what.as_ref().is_some_and(|what| what.op == Operation::Move)
        {
            value = source;
            continue;
        }
        // A reload is a web's own source, not an input.
        return (!is_reload(body, home) && exact_in(one, 8)).then_some(home);
    }
    None
}

fn fixed(cell: &Mem) -> bool {
    cell.addr.is_some() && cell.base.is_none() && cell.index.is_none() && cell.selector.is_none()
}

/// Whether the instruction at `home` reloads what a float store before it in
/// its block wrote to the same fixed cell: `fst [c]; v = fld [c]`.
fn is_reload(
    body: &LirBody,
    home: (usize, usize),
) -> bool {
    let insns = &body.blocks[home.0].insns;
    let one = &insns[home.1];
    if !(_loads_memory(one.what.as_ref()) && one.what.as_ref().is_some_and(|what| name_is(what, "fld"))) {
        return false;
    }
    let cell = cell_of(one);
    fixed(cell)
        && insns[..home.1].iter().rev().find_map(|before| {
            let what = before.what.as_ref()?;
            what.dests
                .iter()
                .any(|dest| matches!(dest, Loc::Mem(dest) if dest == cell))
                .then_some(what.op == Operation::FloatStore)
        }) == Some(true)
}

/// `body` with each web it can home read from its cell; none where there is
/// none. One web a round, each on the body the last one left; a web tried is
/// not tried again.
fn homed(
    body: &LirBody,
    prices: &Prices,
) -> Option<LirBody> {
    let mut tried: HashSet<u32> = HashSet::default();
    let mut now: Option<LirBody> = None;
    while let Some(made) = home_one(now.as_ref().unwrap_or(body), prices, &mut tried) {
        now = Some(made);
    }
    now
}

/// How a member of a web is defined.
#[derive(Clone, Copy, PartialEq)]
enum Def {
    /// A copy of another member: it goes.
    Copy,
    /// A copy of an exact value: a store of that value to the cell.
    CopyExact(u32),
    /// A reload of the cell: it goes.
    Reload,
    /// `fldz`, `fld1` or a narrow load: kept, and stored to the cell.
    Exact,
}

/// The first web, by its smallest value, that homing pays for, and `body`
/// with it homed. Each web planned is put in `tried`.
fn home_one(
    body: &LirBody,
    prices: &Prices,
    tried: &mut HashSet<u32>,
) -> Option<LirBody> {
    if body.blocks.iter().any(|block| !block.phis.is_empty()) {
        return None;
    }
    let mut defined: HashMap<u32, (usize, usize)> = HashMap::default();
    let mut defs: HashMap<u32, usize> = HashMap::default();
    let mut places: HashMap<u32, Vec<(usize, usize)>> = HashMap::default();
    let mut copies: Vec<(u32, u32)> = Vec::new();
    let mut reloaded: Vec<u32> = Vec::new();
    for (b, block) in body.blocks.iter().enumerate() {
        for (i, one) in block.insns.iter().enumerate() {
            for value in &one.defines {
                *defs.entry(*value).or_default() += 1;
                defined.insert(*value, (b, i));
                places.entry(*value).or_default().push((b, i));
            }
            if let Some((result, source)) = copy_of(one) {
                copies.push((result, source));
            } else if is_reload(body, (b, i)) {
                reloaded.extend(one.defines.iter().copied());
            }
        }
    }
    if reloaded.is_empty() {
        return None;
    }
    // A copy of an exact value is a web's input, not a member: one `fldz`
    // copied once starts two variables.
    let inputs: HashSet<u32> = copies
        .iter()
        .filter(|(result, source)| defs.get(result) == Some(&1) && exact_root(body, &defined, &defs, *source).is_some())
        .map(|(result, _)| *result)
        .collect();
    let mut parent: HashMap<u32, u32> = HashMap::default();
    fn root(
        parent: &mut HashMap<u32, u32>,
        value: u32,
    ) -> u32 {
        let up = *parent.entry(value).or_insert(value);
        if up == value {
            return value;
        }
        let top = root(parent, up);
        parent.insert(value, top);
        top
    }
    for (result, source) in &copies {
        if !inputs.contains(result) && !inputs.contains(source) && exact_root(body, &defined, &defs, *source).is_none()
        {
            let (a, b) = (root(&mut parent, *result), root(&mut parent, *source));
            if a != b {
                parent.insert(a, b);
            }
        }
    }
    // The webs a reload defines a member of.
    let mut webs: std::collections::BTreeMap<u32, HashSet<u32>> = std::collections::BTreeMap::new();
    let mut seeds: Vec<u32> = reloaded.clone();
    seeds.sort_unstable();
    let roots: HashSet<u32> = seeds.iter().map(|value| root(&mut parent, *value)).collect();
    let mut values: Vec<u32> = parent.keys().copied().chain(seeds).collect();
    values.sort_unstable();
    values.dedup();
    for value in values {
        let top = root(&mut parent, value);
        if roots.contains(&top) {
            webs.entry(top).or_default().insert(value);
        }
    }
    let mut ordered: Vec<(u32, HashSet<u32>)> =
        webs.into_values().map(|members| (*members.iter().min().expect("a web has a member"), members)).collect();
    ordered.sort_unstable_by_key(|(first, _)| *first);
    let runs = crate::analysis::frequency::Frequency::of(body);
    for (first, members) in ordered {
        // A value one reload defines alone is `FloatFold`'s: a web is a
        // variable with more than one definition.
        let definitions: usize = members.iter().map(|value| defs.get(value).copied().unwrap_or(0)).sum();
        if definitions < 2 || !tried.insert(first) {
            continue;
        }
        let Some(kinds) = kinds(body, &members, &places, &defined, &defs) else { continue };
        if let Some(plan) = plan(body, &members, &kinds, &runs, prices) {
            let mut insns: Vec<Vec<Arc<Insn>>> = body.blocks.iter().map(|block| block.insns.to_vec()).collect();
            let mut fresh = body.next_value();
            apply(&mut insns, &plan, &members, &mut fresh);
            return Some(
                body.with_blocks(body.blocks.iter().zip(insns).map(|(block, list)| block.with_insns(list)).collect()),
            );
        }
    }
    None
}

/// A plain float copy: `result := source`.
fn copy_of(one: &Insn) -> Option<(u32, u32)> {
    _float_copy(one).filter(|_| one.what.as_ref().is_some_and(|what| what.op == Operation::Move))
}

/// How each definition of each member is made, by place; none where one is
/// not a kind homing takes.
fn kinds(
    body: &LirBody,
    members: &HashSet<u32>,
    places: &HashMap<u32, Vec<(usize, usize)>>,
    defined: &HashMap<u32, (usize, usize)>,
    defs: &HashMap<u32, usize>,
) -> Option<HashMap<(usize, usize), Def>> {
    let mut kinds = HashMap::default();
    for member in members {
        for &place in places.get(member)? {
            let one = &body.blocks[place.0].insns[place.1];
            let kind = if let Some((_, source)) = copy_of(one) {
                if members.contains(&source) {
                    Def::Copy
                } else {
                    exact_root(body, defined, defs, source)?;
                    Def::CopyExact(source)
                }
            } else if one.defines.len() != 1 || one.volatile || one.group.is_some() || !one.clobbers.is_empty() {
                return None;
            } else if is_reload(body, place) {
                Def::Reload
            } else if exact_in(one, 8) {
                Def::Exact
            } else {
                return None;
            };
            kinds.insert(place, kind);
        }
    }
    Some(kinds)
}

/// What homing a web changes.
struct Plan {
    /// A reload of the cell, to make again at each read.
    load: Arc<Insn>,
    /// A store to the cell, to store an exact value with.
    store: Arc<Insn>,
    kinds: HashMap<(usize, usize), Def>,
}

fn plan(
    body: &LirBody,
    members: &HashSet<u32>,
    kinds: &HashMap<(usize, usize), Def>,
    runs: &crate::analysis::frequency::Frequency,
    prices: &Prices,
) -> Option<Plan> {
    let insns: Vec<Vec<Arc<Insn>>> = body.blocks.iter().map(|block| block.insns.to_vec()).collect();
    // One cell: every reload's.
    let reloads: Vec<(usize, usize)> =
        kinds.iter().filter(|(_, kind)| **kind == Def::Reload).map(|(place, _)| *place).collect();
    let load = Arc::clone(&insns[reloads.first()?.0][reloads.first()?.1]);
    let cell = cell_of(&load).clone();
    if reloads.iter().any(|place| *cell_of(&insns[place.0][place.1]) != cell) {
        return None;
    }
    // An exact value must be exact in the cell.
    for (place, kind) in kinds {
        let exact = match kind {
            Def::Exact => exact_in(&insns[place.0][place.1], cell.width),
            Def::CopyExact(_) => true,
            _ => true,
        };
        if !exact {
            return None;
        }
    }
    let writes = |one: &Arc<Insn>| !Arc::ptr_eq(one, &load) && !_keeps(one, &load, &cell, true, body);
    let store = insns
        .iter()
        .flatten()
        .find(
            |one| one.what
                .as_ref()
                .is_some_and(
                    |what| what.op == Operation::FloatStore
                        && matches!(what.dests.as_slice(), [Loc::Mem(dest)] if *dest == cell)
                        && matches!(what.sources.as_slice(), [Loc::Held(_)]),
                ),
        )?;
    // No member is live after a write of the cell, nor where a store is made
    // (it writes the cell).
    let (_, out) = crate::backend::liverows::live_among(body, |value| members.contains(&value));
    for (b, block) in body.blocks.iter().enumerate() {
        let mut live: HashSet<u32> = out.get(&block.at).map(|set| set.iter().collect()).unwrap_or_default();
        for (i, one) in insns[b].iter().enumerate().rev() {
            if writes(one) && !live.is_empty() {
                return None;
            }
            for value in &one.defines {
                live.remove(value);
            }
            let stored_here = matches!(kinds.get(&(b, i)), Some(Def::CopyExact(_) | Def::Exact));
            if stored_here && live.iter().any(|value| !one.defines.contains(value)) {
                return None;
            }
            live.extend(one.uses.iter().copied().filter(|value| members.contains(value)));
        }
    }
    // The price: the reloads that go against the reads and stores made.
    let member = |value: u32| members.contains(&value);
    let at_runs = |b: usize| runs.block(body.blocks[b].at);
    let (mut saved, mut spent, mut bytes) = (0.0, 0.0, 0);
    for (place, kind) in kinds {
        match kind {
            Def::Reload => {
                saved += at_runs(place.0) * prices.load as f64;
                bytes -= CELL_FORM;
            }
            Def::CopyExact(_) | Def::Exact => {
                spent += at_runs(place.0) * prices.store as f64;
                bytes += CELL_FORM;
            }
            Def::Copy => {}
        }
    }
    for (b, list) in insns.iter().enumerate() {
        for (i, one) in list.iter().enumerate() {
            if kinds.contains_key(&(b, i)) || !one.uses.iter().any(|value| member(*value)) {
                continue;
            }
            match foldable(one, member) {
                Some(class) => {
                    let (stack, memory) = prices.arith[class];
                    spent += at_runs(b) * (memory - stack) as f64;
                    bytes += CELL_FORM - REGISTER_FORM;
                }
                None => {
                    spent += at_runs(b) * prices.load as f64;
                    bytes += CELL_FORM;
                }
            }
        }
    }
    let pays = if prices.size { bytes < 0 || (bytes == 0 && saved > spent) } else { saved > spent };
    pays.then(|| Plan { load, store: Arc::clone(store), kinds: kinds.clone() })
}

/// The web read from its cell: a reload of the cell before each read, the
/// copies and reloads gone, an exact value stored where it is made.
fn apply(
    insns: &mut [Vec<Arc<Insn>>],
    plan: &Plan,
    members: &HashSet<u32>,
    fresh: &mut u32,
) {
    let loaded = plan.load.defines[0];
    let stored = match plan.store.what.as_ref().map(|what| what.sources.as_slice()) {
        Some([Loc::Held(held)]) => held.value,
        _ => unreachable!("a store of one value"),
    };
    let store_of = |value: u32| plan.store.renamed(&|name| if name == stored { value } else { name });
    for (b, list) in insns.iter_mut().enumerate() {
        let mut made: Vec<Arc<Insn>> = Vec::with_capacity(list.len());
        for (i, one) in list.iter().enumerate() {
            match plan.kinds.get(&(b, i)) {
                Some(Def::Copy | Def::Reload) => continue,
                Some(Def::CopyExact(source)) => {
                    made.push(store_of(*source));
                    continue;
                }
                Some(Def::Exact) => {
                    let value = *fresh;
                    *fresh += 1;
                    let member = one.defines[0];
                    made.push(one.renamed(&|name| if name == member { value } else { name }));
                    made.push(store_of(value));
                    continue;
                }
                None => {}
            }
            let mut read: Vec<u32> = one.uses.iter().copied().filter(|value| members.contains(value)).collect();
            read.sort_unstable();
            read.dedup();
            if read.is_empty() {
                made.push(Arc::clone(one));
                continue;
            }
            let mut rename: HashMap<u32, u32> = HashMap::default();
            for member in read {
                let value = *fresh;
                *fresh += 1;
                made.push(plan.load.renamed(&|name| if name == loaded { value } else { name }));
                rename.insert(member, value);
            }
            made.push(one.renamed(&|name| rename.get(&name).copied().unwrap_or(name)));
        }
        *list = made;
    }
}
