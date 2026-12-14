//! Where a block local's bytes are live, from its lifetime markers, so that
//! locals never live together can share a frame slot.
//!
//! # How it works
//! A local is tracked only if it is an `alloca` with a marker; every use of it
//! but its markers (pointer arithmetic followed) must fall inside its
//! lifetime. Any other local is live throughout and shares with none.
//!
//! A forward fixed point finds, for each block, the tracked locals live on
//! entry: a local is live at a block start if it is live at the end of any
//! predecessor. Inside a block, the local's first use after its
//! `llvm.lifetime.start` adds the object (the start marker itself where it has
//! two start or end markers) and `llvm.lifetime.end` removes it. The walk
//! numbers the positions where each object is live and merges them into
//! segments.
//!
//! ```mermaid
//! %%{init: {'theme':'base','themeVariables':{'fontFamily':'Segoe UI, Helvetica Neue, Arial, DejaVu Sans, sans-serif','fontSize':'15px','textColor':'#64748b','titleColor':'#64748b','gridColor':'#94a3b8','sectionBkgColor':'transparent','sectionBkgColor2':'transparent','altSectionBkgColor':'transparent','taskTextColor':'#ffffff','taskTextOutsideColor':'#64748b','taskTextLightColor':'#ffffff','taskTextDarkColor':'#ffffff','doneTaskBkgColor':'#16a34a','doneTaskBorderColor':'#166534','activeTaskBkgColor':'#2563eb','activeTaskBorderColor':'#1e40af','critBkgColor':'#dc2626','critBorderColor':'#991b1b','taskBkgColor':'#475569','taskBorderColor':'#334155','todayLineColor':'transparent'},'gantt':{'barHeight':34,'barGap':12,'topPadding':48,'leftPadding':150,'fontSize':14,'sectionFontSize':14,'numberSectionStyles':2}}}%%
//! gantt
//!   dateFormat X
//!   axisFormat %s
//!   tickInterval 1second
//!   section %a
//!   S∶ lifetime.start :milestone, t10, 2, 2
//!   segment of %a, positions 2 to 4 :done, t14, 3, 5
//!   s∶ store :milestone, t11, 3, 3
//!   l∶ load :milestone, t12, 4, 4
//!   E∶ lifetime.end :milestone, t13, 5, 5
//! ```
//!
//! *Positions of one alloca's lifetime markers and accesses* Axis: 1 position
//! 0; 2 1: lifetime.start; 3 2: store; 4 3: load; 5 4: lifetime.end; 6 position
//! 5. The segment starts at the store.
//!
//! An access at a position where the object is not live (a use before its
//! start, or after its end) disqualifies it: it is dropped from the result and
//! so shares nothing.
//!
//! # Example
//! No example: no dump prints the intervals, and no test compares them as text.
//! Read `slots.rs`, where they decide which locals share a cell.
//!
//! # Used by
//! `isel` takes the intervals in its own instruction numbering; `slots` then
//! lets the locals whose intervals do not overlap share a slot.

use llrm_mir::dense::{IdMap, IdSet};
use llrm_mir::module::{BlockId, Function, InstId, ValueDef, ValueId};
use llrm_mir::opcode::Opcode;

use crate::analysis::intervals::{Interval, Segment};
use crate::support::hash::IndexMap;

/// What a lifetime marker says: its object, and whether it starts or ends.
pub struct Marker {
    pub object: ValueId,
    pub starts: bool,
}

/// The instructions that use `object` other than its markers, pointer
/// arithmetic on it followed: a load, a store, a call it is passed to. The
/// markers are trusted for what the code does not show, as LLVM's
/// StackColoring trusts them (`-protect-from-escaped-allocas` off): a pointer
/// to the object is not used past its end.
fn accesses(
    function: &Function,
    object: ValueId,
    marker: &impl Fn(InstId) -> Option<Marker>,
) -> Option<Vec<InstId>> {
    let mut found = Vec::new();
    let mut pending = vec![object];
    while let Some(value) = pending.pop() {
        for one in function.users(value) {
            let instruction = function.instruction(one.user);
            match (&instruction.opcode, one.index) {
                _ if marker(one.user).is_some() => {}
                (Opcode::GetElementPtr { .. }, 0) => pending.push(instruction.result?),
                _ => found.push(one.user),
            }
        }
    }
    Some(found)
}

/// Which locals are live before each instruction, from any predecessor:
/// `begins` adds, `ends` removes. `visit` sees the instruction, that set and
/// what the instruction begins.
fn walk(
    function: &Function,
    layout: &[BlockId],
    begins: &IdMap<InstId, Vec<ValueId>>,
    ends: impl Fn(InstId) -> Option<ValueId>,
    mut visit: impl FnMut(InstId, &IdSet<ValueId>, &[ValueId]),
) {
    let started = |inst: InstId| begins.get(&inst).map_or(&[][..], Vec::as_slice);
    let step = |state: &mut IdSet<ValueId>, inst: InstId| {
        state.extend(started(inst).iter().copied());
        if let Some(object) = ends(inst) {
            state.remove(&object);
        }
    };
    let in_layout: IdSet<BlockId> = layout.iter().copied().collect();
    let mut entering: IdMap<BlockId, IdSet<ValueId>> = IdMap::new();
    for &block in layout {
        entering.insert(block, IdSet::new());
    }
    loop {
        let mut changed = false;
        for &block in layout {
            let mut state = entering.get(&block).expect("a block of the layout").clone();
            for inst in function.iter_block(block) {
                step(&mut state, inst);
            }
            for successor in function.successors(block).into_iter().filter(|one| in_layout.contains(one)) {
                let into = entering.get_mut(&successor).expect("a block of the layout");
                for value in state.iter() {
                    changed |= into.insert(value);
                }
            }
        }
        if !changed {
            break;
        }
    }
    for &block in layout {
        let mut state = entering.get(&block).expect("a block of the layout").clone();
        for inst in function.iter_block(block) {
            visit(inst, &state, started(inst));
            step(&mut state, inst);
        }
    }
}

/// Per local, the positions `positions` gives the instructions it is live at.
#[derive(Default)]
struct Runs(IdMap<ValueId, Vec<Segment>>);

impl Runs {
    fn live_at(
        &mut self,
        object: ValueId,
        at: i64,
    ) {
        let runs = self.0.get_or_insert_with(object, Vec::new);
        match runs.last_mut() {
            Some(last) if last.end == at => last.end = at + 1,
            Some(last) if last.end == at + 1 => {}
            _ => runs.push(Segment { start: at, end: at + 1 }),
        }
    }

    /// The interval of each of `objects`, its runs merged.
    fn intervals(
        mut self,
        objects: impl Iterator<Item = ValueId>,
    ) -> IdMap<ValueId, Interval> {
        let mut found = IdMap::new();
        for object in objects {
            let mut runs = self.0.remove(&object).unwrap_or_default();
            runs.sort_by_key(|one| (one.start, one.end));
            let mut merged: Vec<Segment> = Vec::new();
            for run in runs {
                match merged.last_mut() {
                    Some(last) if run.start <= last.end => last.end = last.end.max(run.end),
                    _ => merged.push(run),
                }
            }
            found.insert(object, Interval::new(object.0, merged));
        }
        found
    }
}

/// The tracked locals' live ranges, and where each begins at a first use.
#[derive(Default)]
pub struct Lifetimes {
    /// In `positions`' numbering.
    pub live: IdMap<ValueId, Interval>,
    /// The same from the markers alone.
    pub marked: IdMap<ValueId, Interval>,
    /// By instruction, the locals whose lifetime begins there and not at their
    /// marker.
    pub first_uses: IdMap<InstId, Vec<ValueId>>,
}

pub fn intervals(
    function: &Function,
    layout: &[BlockId],
    positions: &IndexMap<InstId, i64>,
    marker: impl Fn(InstId) -> Option<Marker>,
) -> Lifetimes {
    let mut tracked: IdMap<ValueId, Vec<InstId>> = IdMap::new();
    for &block in layout {
        for inst in function.iter_block(block) {
            if let Some(Marker { object, .. }) = marker(inst)
                && matches!(
                    function.value(object).def,
                    ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Alloca { .. })
                )
                && let Some(touching) = accesses(function, object, &marker)
            {
                tracked.get_or_insert_with(object, || touching);
            }
        }
    }
    if tracked.is_empty() {
        return Lifetimes::default();
    }
    // By the markers alone, to find a local used outside its lifetime.
    let mut by_marker: IdMap<InstId, Vec<ValueId>> = IdMap::new();
    let mut markers: IdMap<ValueId, (u32, u32)> = IdMap::new();
    for inst in layout.iter().flat_map(|&block| function.iter_block(block)) {
        if let Some(Marker { object, starts }) = marker(inst).filter(|one| tracked.contains_key(&one.object)) {
            let count = markers.get_or_insert_with(object, Default::default);
            if starts {
                count.0 += 1;
                by_marker.get_or_insert_with(inst, Vec::new).push(object);
            } else {
                count.1 += 1;
            }
        }
    }
    let ends = |inst: InstId| marker(inst).filter(|one| !one.starts).map(|one| one.object);
    let mut violated: IdSet<ValueId> = IdSet::new();
    // By instruction, the tracked locals it touches: asked per instruction
    // of the walk, so that a function of many locals does not ask each of
    // them about each instruction.
    let mut touched_by: IdMap<InstId, Vec<ValueId>> = IdMap::new();
    for (object, touching) in tracked.iter() {
        for &inst in touching {
            let objects = touched_by.get_or_insert_with(inst, Vec::new);
            if !objects.contains(&object) {
                objects.push(object);
            }
        }
    }
    let mut by_markers = Runs::default();
    walk(function, layout, &by_marker, ends, |inst, state, started| {
        for object in state.iter().chain(started.iter().copied()) {
            by_markers.live_at(object, positions[&inst]);
        }
        for &object in touched_by.get(&inst).into_iter().flatten() {
            llrm_mir::counts::bump(llrm_mir::counts::Event::LifetimeTouchChecks);
            if !state.contains(&object) {
                violated.insert(object);
            }
        }
    });
    // A lifetime begins at the first use after its start marker
    // (`-stackcoloring-lifetime-start-on-first-use`), so locals whose markers
    // overlap still share. A local with two start or end markers begins at the
    // marker (the pin's `ConservativeSlots`, PR27903).
    let mut begins: IdMap<InstId, Vec<ValueId>> = IdMap::new();
    let mut on_use: IdSet<ValueId> = IdSet::new();
    for (object, touching) in tracked.iter() {
        if markers.get(&object).is_some_and(|&(starts, ends)| starts > 1 || ends > 1) {
            for (inst, started) in by_marker.iter() {
                if started.contains(&object) {
                    begins.get_or_insert_with(inst, Vec::new).push(object);
                }
            }
        } else {
            if !violated.contains(&object) {
                on_use.insert(object);
            }
            for &inst in touching {
                begins.get_or_insert_with(inst, Vec::new).push(object);
            }
        }
    }
    let mut by_use = Runs::default();
    let mut first_uses: IdMap<InstId, Vec<ValueId>> = IdMap::new();
    walk(function, layout, &begins, ends, |inst, state, started| {
        let at = positions[&inst];
        // Where it was not yet live: a later access is already in order, and a
        // start node there would split a load from its store.
        for &object in started.iter().filter(|&object| on_use.contains(object) && !state.contains(object)) {
            let objects = first_uses.get_or_insert_with(inst, Vec::new);
            if !objects.contains(&object) {
                objects.push(object);
            }
        }
        // Live at the instruction that begins it, though it enters the state
        // after.
        for object in state.iter().chain(started.iter().copied()) {
            by_use.live_at(object, at);
        }
    });
    let kept = || tracked.keys().filter(|object| !violated.contains(object));
    Lifetimes { live: by_use.intervals(kept()), marked: by_markers.intervals(kept()), first_uses }
}
