//! StackColoring
//! ([source](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/StackColoring.cpp#L1)),
//! shared by every target: the static allocas whose lifetimes never overlap
//! share one frame object.
//!
//! # Example
//! Two `[64 x i32]` allocas, each live between its own `llvm.lifetime.start`
//! and `.end`, were a 512-byte frame; they are one 256-byte object (jpeg's
//! frame went from 400 to 336 bytes, the pin's). Without markers each alloca
//! keeps its own.
//!
//! # Used by
//! - [`crate::backend::selectiondag::dag_function`], which groups the allocas
//!   before the DAG is built (`share_frame`).
//! - `llrm-wasm`, which applies the grouping to its machine code after
//!   selection (`color_frame`).

/// DEVIATE SC1 (owner translate, exit 2027-03-24, checked 2026-12-24, card
/// docs/working/deviation-card-x87-structural-2026-12-24.md): the pin's
/// StackColoring runs on MIR after selection and merges the frame objects its
/// LIFETIME_START/END pseudos bound; this groups the allocas on the IR, with
/// the old selector's rule, before the objects are made. Same frames on the
/// shapes measured ((4,4) -> (4,2)); exit: the MIR-level pass over the markers
/// the DAG builder keeps. Grouping before selection, it also has to hold the
/// order the pin's reads off the code: `first_uses`.
///
/// What StackColoring grouped.
pub struct Sharing {
    /// The frame object of each alloca of `sizes`.
    pub groups: Vec<(llrm_mir::module::ValueId, i32)>,
    /// By instruction, the locals that begin there and share a slot with one
    /// their markers overlap: the DAG builder starts their lifetime again,
    /// which keeps the slot's last accesses before theirs.
    pub first_uses: llrm_mir::dense::IdMap<llrm_mir::module::InstId, Vec<llrm_mir::module::ValueId>>,
}

/// StackColoring over the IR's lifetime markers (`llvm.lifetime.start` and
/// `.end`, which the builder keeps as chain nodes): the frame object of each
/// static alloca in `sizes` (value, bytes, alignment), locals never live
/// together sharing one, the largest first. Without markers, or after a
/// second return from `setjmp`, each has its own.
pub fn shared_allocas(
    module: &llrm_mir::module::Module,
    function: &llrm_mir::module::Function,
    sizes: &[(llrm_mir::module::ValueId, i64, i64)],
) -> Sharing {
    use llrm_mir::intrinsics::Intrinsic;
    let own = || Sharing {
        groups: sizes.iter().enumerate().map(|(at, (value, _, _))| (*value, at as i32)).collect(),
        first_uses: Default::default(),
    };
    if llrm_mir::memory::calls_returns_twice(module, function) {
        return own();
    }
    let layout: Vec<llrm_mir::module::BlockId> = function.layout().to_vec();
    let positions: crate::support::hash::IndexMap<_, i64> = layout
        .iter()
        .flat_map(|&block| function.iter_block(block))
        .enumerate()
        .map(|(at, inst)| (inst, at as i64))
        .collect();
    let lifetimes = crate::backend::lifetimes::intervals(function, &layout, &positions, |inst| {
        let global = llrm_mir::memory::callee(&module.context, function, inst)?;
        let starts = match module.global(global).intrinsic()? {
            Intrinsic::LifetimeStart => true,
            Intrinsic::LifetimeEnd => false,
            _ => return None,
        };
        let llrm_mir::module::Operand::Value(object) = *function.instruction(inst).operands.get(1)? else {
            return None;
        };
        Some(crate::backend::lifetimes::Marker { object, starts })
    });
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&at| (-sizes[at].1, at));
    let mut colors: Vec<crate::backend::slots::Color> = Vec::new();
    let mut group_of = vec![0i32; sizes.len()];
    for at in order {
        let (value, size, _) = &sizes[at];
        let interval = lifetimes.live.get(value);
        let size = (*size + *size % 2) as u32;
        let color = interval.and_then(|interval| crate::backend::slots::choose(&colors, interval, size, &[]));
        let color = color.unwrap_or_else(|| {
            colors.push((colors.len() as i64, size, Vec::new()));
            colors.len() - 1
        });
        colors[color]
            .2
            .push(
                match interval {
                    Some(interval) => interval.clone(),
                    // Live throughout: it fits no other.
                    None => crate::analysis::intervals::Interval::new(
                        0,
                        vec![crate::analysis::intervals::Segment { start: i64::MIN, end: i64::MAX }],
                    ),
                },
            );
        group_of[at] = color as i32;
    }
    // Where the markers keep a slot's holders apart, they order them too.
    let marked = |at: usize| lifetimes.marked.get(&sizes[at].0);
    let unordered: llrm_mir::dense::IdSet<llrm_mir::module::ValueId> = (0..sizes.len())
        .filter(|&at| {
            (0..sizes.len()).any(|other| {
                other != at
                    && group_of[other] == group_of[at]
                    && marked(at).zip(marked(other)).is_some_and(|(one, two)| one.overlaps(two))
            })
        })
        .map(|at| sizes[at].0)
        .collect();
    let mut first_uses = lifetimes.first_uses;
    first_uses.retain(|_, objects| {
        objects.retain(|object| unordered.contains(object));
        !objects.is_empty()
    });
    Sharing { groups: sizes.iter().zip(group_of).map(|((value, _, _), group)| (*value, group)).collect(), first_uses }
}

/// What StackColoring decided: the frame object each static alloca moves to,
/// and the objects that remain.
pub struct Coloring {
    /// New frame index by old, in the order of `sizes`.
    pub colors: Vec<i32>,
    /// The (size, alignment) of each remaining object: the largest of its
    /// group.
    pub objects: Vec<(i64, i64)>,
    /// [`Sharing::first_uses`].
    pub first_uses: llrm_mir::dense::IdMap<llrm_mir::module::InstId, Vec<llrm_mir::module::ValueId>>,
}

/// The coloring of the static allocas `sizes` (value, bytes, alignment, in
/// frame index order), applied by the target to its machine code after
/// selection: the DAG then still tells the allocas apart.
pub fn color_frame(
    module: &llrm_mir::module::Module,
    function: &llrm_mir::module::Function,
    sizes: &[(llrm_mir::module::ValueId, i64, i64)],
) -> Coloring {
    let Sharing { groups, first_uses } = shared_allocas(module, function, sizes);
    let mut colors: Vec<i32> = groups.into_iter().map(|(_, group)| group).collect();
    let count = colors.iter().map(|group| *group + 1).max().unwrap_or(0) as usize;
    // The pin keeps the surviving slots in their own order and drops the
    // merged ones, so a group sits where its largest member did.
    let mut first = vec![usize::MAX; count];
    for (at, &group) in colors.iter().enumerate() {
        let largest = &mut first[group as usize];
        if *largest == usize::MAX || sizes[at].1 > sizes[*largest].1 {
            *largest = at;
        }
    }
    let mut by_first: Vec<usize> = (0..count).collect();
    by_first.sort_by_key(|&group| first[group]);
    let mut renumbered = vec![0i32; count];
    for (index, group) in by_first.into_iter().enumerate() {
        renumbered[group] = index as i32;
    }
    for group in &mut colors {
        *group = renumbered[*group as usize];
    }
    let mut objects = vec![(0, 1); count];
    for ((_, size, align), &group) in sizes.iter().zip(&colors) {
        let object = &mut objects[group as usize];
        *object = (object.0.max(*size), object.1.max(*align));
    }
    Coloring { colors, objects, first_uses }
}

/// The frame objects (size, alignment) of the static allocas `sizes` after
/// sharing, numbered as `info` now numbers them (before selection, SC1): the
/// groups in the order they were made, largest first.
pub fn share_frame(
    module: &llrm_mir::module::Module,
    function: &llrm_mir::module::Function,
    info: &mut crate::backend::selectiondag::function_lowering::FunctionLoweringInfo,
    sizes: &[(llrm_mir::module::ValueId, i64, i64)],
) -> Vec<(i64, i64)> {
    let Sharing { groups, first_uses } = shared_allocas(module, function, sizes);
    let count = groups.iter().map(|(_, group)| *group + 1).max().unwrap_or(0);
    info.share_allocas(groups.iter().cloned(), count, first_uses);
    let mut objects = vec![(0, 1); count as usize];
    for ((_, size, align), (_, group)) in sizes.iter().zip(&groups) {
        let object = &mut objects[*group as usize];
        *object = (object.0.max(*size), object.1.max(*align));
    }
    objects
}

#[cfg(test)]
mod tests {
    /// How many instructions get a second start for a slot `%a` and `%b`
    /// share; `body` has their markers and uses.
    fn second_starts(body: &str) -> usize {
        let text = format!(
            "declare void @use(ptr)
declare void @llvm.lifetime.start.p0(i64, ptr)
declare void @llvm.lifetime.end.p0(i64, ptr)
define void @f() {{
  %a = alloca [16 x i32]
  %b = alloca [16 x i32]
{body}
  ret void
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let function = module.functions().map(|(_, _, one)| one).find(|one| one.layout().len() == 1);
        let function = function.expect("@f");
        let sizes: Vec<_> = function
            .iter_block(function.layout()[0])
            .filter(|&inst| matches!(
                function.instruction(inst).opcode,
                llrm_mir::opcode::Opcode::Alloca { .. }
            ))
            .map(|inst| (function.instruction(inst).result.expect("an address"), 64, 4))
            .collect();
        let sharing = super::shared_allocas(&module, function, &sizes);
        assert_eq!(sharing.groups[0].1, sharing.groups[1].1, "one slot");
        sharing.first_uses.len()
    }

    /// Started again where the markers already keep a slot's holders apart,
    /// 16-bit x86 `-Os` grew `regparm3_matrix_31` by 20 bytes.
    #[test]
    fn a_second_start_only_where_the_markers_overlap() {
        let start = |name: &str| format!("  call void @llvm.lifetime.start.p0(i64 64, ptr %{name})\n");
        let end = |name: &str| format!("  call void @llvm.lifetime.end.p0(i64 64, ptr %{name})\n");
        let used = |name: &str| format!("  call void @use(ptr %{name})\n");
        let apart = [start("a"), used("a"), end("a"), start("b"), used("b"), end("b")].concat();
        assert_eq!(second_starts(&apart), 0);
        let overlapping = [start("a"), start("b"), used("a"), end("a"), used("b"), end("b")].concat();
        // `%a`'s and `%b`'s first uses.
        assert_eq!(second_starts(&overlapping), 2);
    }

    /// Many locals, each used once: `lifetimes::intervals` asked every tracked
    /// local about every instruction of the walk (80 locals over 400
    /// instructions: 32,000 asks), 0.5 G of the 24 G compile of synth.c.
    #[test]
    fn the_walk_asks_each_instruction_only_of_the_locals_it_touches() {
        use llrm_mir::counts::{Event, get};
        let locals = 80;
        let mut body = String::new();
        for at in 0..locals {
            body.push_str(&format!("  %l{at} = alloca [16 x i32]\n"));
        }
        for at in 0..locals {
            body.push_str(&format!("  call void @llvm.lifetime.start.p0(i64 64, ptr %l{at})\n"));
            body.push_str(&format!("  call void @use(ptr %l{at})\n"));
            body.push_str(&format!("  call void @llvm.lifetime.end.p0(i64 64, ptr %l{at})\n"));
        }
        let text = format!(
            "declare void @use(ptr)
declare void @llvm.lifetime.start.p0(i64, ptr)
declare void @llvm.lifetime.end.p0(i64, ptr)
define void @f() {{
{body}  ret void
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let function = module.functions().map(|(_, _, one)| one).find(|one| one.layout().len() == 1).expect("@f");
        let sizes: Vec<_> = function
            .iter_block(function.layout()[0])
            .filter(|&inst| matches!(
                function.instruction(inst).opcode,
                llrm_mir::opcode::Opcode::Alloca { .. }
            ))
            .map(|inst| (function.instruction(inst).result.expect("an address"), 64, 4))
            .collect();
        let before = get(Event::LifetimeTouchChecks);
        let _ = super::shared_allocas(&module, function, &sizes);
        let asks = get(Event::LifetimeTouchChecks) - before;
        // One ask per (instruction, local it touches): the `use` of each.
        assert!(asks >= locals as u64, "the walk asked nothing: the counter is not reading the walk");
        assert!(asks <= 2 * locals as u64, "{asks} asks for {locals} locals");
    }
}
