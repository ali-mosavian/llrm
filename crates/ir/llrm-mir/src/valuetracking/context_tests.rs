use crate::datalayout::DataLayout;
use crate::domtree::DomTree;
use crate::knownbits::KnownBits;
use crate::module::{GlobalKind, Operand};
use crate::opcode::Opcode;
use crate::parse;
use crate::valuetracking::context::{compute_known_bits_from_context, find_values_affected_by_condition};
use crate::valuetracking::known::compute_known_bits;
use crate::valuetracking::{AssumptionCache, CondContext, Query};

/// What `compute_known_bits_from_context` adds to a `freeze`'s operand at the
/// `freeze`, one line per `freeze` in `vtdump` format. LLVM's `kb` of a
/// `freeze` is its operand's, so the expected lines are
/// `tools/llvmport/vtdump.sh kb`.
fn context_lines(text: &str) -> String {
    let module = parse::module(text).expect("parses");
    let layout = DataLayout::default();
    let mut out = String::new();
    for global in &module.globals {
        let GlobalKind::Function(function) = &global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let dt = DomTree::of(function);
        let assumptions = AssumptionCache::new(&module, function);
        let mut n = function.parameters().len();
        for (_, inst) in function.walk() {
            let instruction = function.instruction(inst);
            if instruction.result.is_none() {
                continue;
            }
            if instruction.opcode == Opcode::Freeze {
                let mut q = Query::new(&module, function, &layout).with_cxt(Some(inst));
                q.dt = Some(&dt);
                q.assumptions = Some(&assumptions);
                let v: Operand = instruction.operands[0];
                let mut known = KnownBits::unknown(q.scalar_bits(v));
                compute_known_bits_from_context(&q, v, &mut known, 0);
                out += &format!("{} {n} kb={}\n", global.name.as_deref().unwrap_or(""), known.print());
            }
            n += 1;
        }
    }
    out
}

/// `assume`s of every shape `computeKnownBitsFromContext` reads: the facts they
/// give a `freeze` after them, none to one they do not dominate.
#[test]
fn test_assume_known_bits_are_llvms() {
    let expected = "ult 2 kb=0000000000000000000000000000????\neq_const 2 kb=00000000000000000000000001001101\neq_and 3 kb=?????????????????????????????101\neq_or 3 kb=000000000000000000000000????0101\neq_shl 3 kb=????0000000000000000000000000101\neq_lshr 3 kb=0000000000000000000000000011????\nne_pow2 3 kb=????????????????????????????1???\noffset 3 kb=????????????????????????????????\nugt_and 4 kb=1111111111111111????????????????\nugt_and 5 kb=1111111111111111????????????????\nult_or 4 kb=000000000000000000000000????????\nult_or 5 kb=000000000000000000000000????????\nuge_nuw_sub 4 kb=1111111111111111????????????????\nuge_nuw_sub 5 kb=????????????????????????????????\nule_nuw_add 4 kb=0000000000000000000000??????????\nule_nuw_add 5 kb=0000000000000000000000??????????\nbool_true 1 kb=1\nbool_false 2 kb=0\ntrunc_bit 2 kb=???????????????????????????????1\ntrunc_nuw_bit 2 kb=00000000000000000000000000000001\ntrunc_cmp 3 kb=????????????????????????00000101\ntrunc_nuw_cmp 3 kb=00000000000000000000000000000???\nnull_eq 2 kb=0000000000000000000000000000000000000000000000000000000000000000\nconflict 3 kb=????????????????????????????????\nswapped 2 kb=????????????????????????????????\nsigned 2 kb=0???????????????????????????????\nlater_block 2 kb=0000000000000000000000000???????\ndominates 3 kb=00000000000000000000000000000???\ndominates 4 kb=00000000000000000000000000000???\nnot_dominating 3 kb=????????????????????????????????\n";
    assert_eq!(context_lines(include_str!("../../tests/vt/context/assume.ll")), expected);
}

/// An `assume` after its context in one block holds there when nothing in
/// between can leave the block.
#[test]
fn test_assume_after_its_context_in_one_block() {
    let expected = "before_assume 1 kb=00000000000000000000000000000???\n";
    assert_eq!(context_lines(include_str!("../../tests/vt/context/order.ll")), expected);
}

/// `computeKnownBits` of the values a `select` or `br` condition tells of, and
/// of a select's arms, under `CondContext(cond, invert)`: the lines of
/// `ctxdump`'s `cc` mode.
fn cond_context_lines(text: &str) -> String {
    let module = parse::module(text).expect("parses");
    let layout = DataLayout::default();
    let mut out = String::new();
    for global in &module.globals {
        let GlobalKind::Function(function) = &global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let name = global.name.as_deref().unwrap_or("");
        let dt = DomTree::of(function);
        let assumptions = AssumptionCache::new(&module, function);
        let insts: Vec<_> = function.walk().map(|(_, inst)| inst).collect();
        let nm = |v: Operand| -> String {
            let Operand::Value(id) = v else { return "?".into() };
            match function.value(id).def {
                crate::module::ValueDef::Argument(k) => format!("a{k}"),
                crate::module::ValueDef::Instruction(i) => {
                    format!("i{}", insts.iter().position(|one| *one == i).expect("placed"))
                }
            }
        };
        for (at, &u) in insts.iter().enumerate() {
            let instruction = function.instruction(u);
            let c = match instruction.opcode {
                Opcode::Select => instruction.operands[0],
                Opcode::Br if instruction.operands.len() == 3 => instruction.operands[0],
                _ => continue,
            };
            let mut base = Query::new(&module, function, &layout).with_cxt(Some(u));
            base.dt = Some(&dt);
            base.assumptions = Some(&assumptions);
            let mut cc = CondContext::new(c);
            find_values_affected_by_condition(&base, c, false, &mut |v| {
                cc.affected_values.insert(v);
            });
            for invert in [false, true] {
                cc.invert = invert;
                let q = base.with_cond_context(&cc);
                let mut vals: Vec<Operand> = cc.affected_values.iter().copied().collect();
                if instruction.opcode == Opcode::Select {
                    vals.extend([instruction.operands[1], instruction.operands[2]]);
                }
                let mut named: Vec<(String, Operand)> = Vec::new();
                for v in vals {
                    let bits = q.scalar_bits(v);
                    if bits == 0 || bits > 128 || !matches!(v, Operand::Value(_)) {
                        continue;
                    }
                    if !named.iter().any(|(n, _)| *n == nm(v)) {
                        named.push((nm(v), v));
                    }
                }
                named.sort_by(|a, b| a.0.cmp(&b.0));
                for (n, v) in named {
                    out += &format!(
                        "{name} cc {} i{at} {} {n} kb={}\n",
                        nm(c),
                        u8::from(invert),
                        compute_known_bits(&q, v, 0).print()
                    );
                }
            }
        }
    }
    out
}

/// Known bits under an injected condition (select arms, `br`, trunc, logical
/// and/or, `not`, a phi that must drop it) are LLVM's; with no
/// `Query::cond_context` the arms of a select learned nothing from it.
#[test]
fn test_cond_context_known_bits_are_llvms() {
    let expected = "ult_arm cc i0 i1 0 a0 kb=0000000000000000000000000000????\n\
         ult_arm cc i0 i1 0 a1 kb=????????????????????????????????\n\
         ult_arm cc i0 i1 1 a0 kb=????????????????????????????????\n\
         ult_arm cc i0 i1 1 a1 kb=????????????????????????????????\n\
         eq_arms cc i0 i1 0 a0 kb=00000000000000000000000000000101\n\
         eq_arms cc i0 i1 1 a0 kb=????????????????????????????????\n\
         mask_eq cc i1 i2 0 a0 kb=?????????????????????????????101\n\
         mask_eq cc i1 i2 0 a1 kb=????????????????????????????????\n\
         mask_eq cc i1 i2 0 i0 kb=00000000000000000000000000000101\n\
         mask_eq cc i1 i2 1 a0 kb=????????????????????????????????\n\
         mask_eq cc i1 i2 1 a1 kb=????????????????????????????????\n\
         mask_eq cc i1 i2 1 i0 kb=00000000000000000000000000000???\n\
         ne_pow2 cc i1 i2 0 a0 kb=????????????????????????????1???\n\
         ne_pow2 cc i1 i2 0 a1 kb=????????????????????????????????\n\
         ne_pow2 cc i1 i2 0 i0 kb=00000000000000000000000000001000\n\
         ne_pow2 cc i1 i2 1 a0 kb=????????????????????????????0???\n\
         ne_pow2 cc i1 i2 1 a1 kb=????????????????????????????????\n\
         ne_pow2 cc i1 i2 1 i0 kb=00000000000000000000000000000000\n\
         trunc_cond cc i0 i1 0 a0 kb=???????????????????????????????1\n\
         trunc_cond cc i0 i1 1 a0 kb=???????????????????????????????0\n\
         trunc_nuw_cond cc i0 i1 0 a0 kb=00000000000000000000000000000001\n\
         trunc_nuw_cond cc i0 i1 1 a0 kb=00000000000000000000000000000000\n\
         trunc_cmp cc i1 i2 0 a0 kb=????????????????????????000000??\n\
         trunc_cmp cc i1 i2 0 a1 kb=????????????????????????????????\n\
         trunc_cmp cc i1 i2 0 i0 kb=000000??\n\
         trunc_cmp cc i1 i2 1 a0 kb=????????????????????????????????\n\
         trunc_cmp cc i1 i2 1 a1 kb=????????????????????????????????\n\
         trunc_cmp cc i1 i2 1 i0 kb=????????\n\
         logical_and cc i2 i3 0 a0 kb=0000000000000000000000000000????\n\
         logical_and cc i2 i3 0 a1 kb=????????????????????????????????\n\
         logical_and cc i2 i3 1 a0 kb=????????????????????????????????\n\
         logical_and cc i2 i3 1 a1 kb=????????????????????????????????\n\
         logical_or cc i2 i3 0 a0 kb=0000000000000000000000000000????\n\
         logical_or cc i2 i3 0 a1 kb=????????????????????????????????\n\
         logical_or cc i2 i3 1 a0 kb=????????????????????????????????\n\
         logical_or cc i2 i3 1 a1 kb=????????????????????????????????\n\
         select_form_and cc i0 i2 0 a0 kb=0000000000000000000000000000????\n\
         select_form_and cc i0 i2 0 i1 kb=?\n\
         select_form_and cc i0 i2 1 a0 kb=????????????????????????????????\n\
         select_form_and cc i0 i2 1 i1 kb=?\n\
         select_form_and cc i2 i3 0 a0 kb=0000000000000000000000000000????\n\
         select_form_and cc i2 i3 0 a1 kb=111111111111111111111111????????\n\
         select_form_and cc i2 i3 1 a0 kb=????????????????????????????????\n\
         select_form_and cc i2 i3 1 a1 kb=????????????????????????????????\n\
         not_cond cc i1 i2 0 a0 kb=????????????????????????????????\n\
         not_cond cc i1 i2 0 a1 kb=????????????????????????????????\n\
         not_cond cc i1 i2 1 a0 kb=0000000000000000000000000000????\n\
         not_cond cc i1 i2 1 a1 kb=????????????????????????????????\n\
         nested cc a2 i1 0 a0 kb=????????????????????????????????\n\
         nested cc a2 i1 0 a1 kb=????????????????????????????????\n\
         nested cc a2 i1 1 a0 kb=????????????????????????????????\n\
         nested cc a2 i1 1 a1 kb=????????????????????????????????\n\
         nested cc i0 i2 0 a0 kb=0000000000000000000000000000????\n\
         nested cc i0 i2 0 i1 kb=????????????????????????????????\n\
         nested cc i0 i2 1 a0 kb=????????????????????????????????\n\
         nested cc i0 i2 1 i1 kb=????????????????????????????????\n\
         branch cc i0 i1 0 a0 kb=0000000000000000000000000000????\n\
         branch cc i0 i1 1 a0 kb=????????????????????????????????\n\
         phi_drops cc i3 i4 0 i1 kb=0000000000000000000000000000????\n\
         phi_drops cc i3 i4 0 i2 kb=00000000000000000000000000000???\n\
         phi_drops cc i3 i4 1 i1 kb=????????????????????????????????\n\
         phi_drops cc i3 i4 1 i2 kb=0???????????????????????????????\n\
         phi_drops cc i5 i6 0 i4 kb=00000000000000000000000000000000\n\
         phi_drops cc i5 i6 1 i4 kb=????????????????????????????????\n\
         phi_arm cc i4 i5 0 a0 kb=0000000000000000000000000000????\n\
         phi_arm cc i4 i5 0 a1 kb=????????????????????????????????\n\
         phi_arm cc i4 i5 0 i3 kb=????????????????????????????????\n\
         phi_arm cc i4 i5 1 a0 kb=????????????????????????????????\n\
         phi_arm cc i4 i5 1 a1 kb=????????????????????????????????\n\
         phi_arm cc i4 i5 1 i3 kb=????????????????????????????????\n\
         null_cond cc i0 i1 0 a0 kb=0000000000000000000000000000000000000000000000000000000000000000\n\
         null_cond cc i0 i1 0 a1 kb=????????????????????????????????????????????????????????????????\n\
         null_cond cc i0 i1 1 a0 kb=????????????????????????????????????????????????????????????????\n\
         null_cond cc i0 i1 1 a1 kb=????????????????????????????????????????????????????????????????\n";
    assert_eq!(cond_context_lines(include_str!("../../tests/vt/context/condctx.ll")), expected);
}

/// `FunctionAnalyses` hands a pass the dominator tree and the assumptions
/// LLVM's `SimplifyQuery` carries: an `assume` bounds `%x` in the block after
/// it.
#[test]
fn test_function_analyses_find_the_assume() {
    use crate::module::Operand;
    let module = crate::parse::module(
        "declare void @llvm.assume(i1)\ndefine i32 @f(i32 %x) {\n  %c = icmp ult i32 %x, 16\n  call void @llvm.assume(i1 %c)\n  %y = add i32 %x, 1\n  ret i32 %y\n}\n",
    )
    .expect("parses");
    let crate::module::GlobalKind::Function(function) = &module.global(module.named("f").expect("@f")).kind else {
        unreachable!()
    };
    let analyses = super::FunctionAnalyses::new(&module, function);
    let add = function
        .walk()
        .map(|(_, inst)| inst)
        .find(|inst| {
            function.instruction(*inst).result.is_some()
                && *inst != function.walk().next().expect("an instruction").1
                && function.instruction(*inst).operands.len() == 2
                && matches!(
                    function.instruction(*inst).opcode,
                    crate::opcode::Opcode::Binary(_)
                )
        })
        .expect("the add");
    let query = analyses.query(&module, function, Some(add));
    let x = Operand::Value(function.parameters()[0]);
    assert_eq!(super::known::compute_known_bits(&query, x, 0).count_min_leading_zeros(), 28, "x u< 16");
    let layout = crate::datalayout::DataLayout::default();
    let without = crate::valuetracking::Query::new(&module, function, &layout).with_cxt(Some(add));
    assert_eq!(
        super::known::compute_known_bits(&without, x, 0).count_min_leading_zeros(),
        0,
        "no assumptions, no fact"
    );
}

/// A function's intrinsic id is found with its name, once: `intrinsic_id` of a
/// call read it from the text of every call the combiner visited. The cached
/// id is the one the text gives, for a suffix, a longer name and a
/// non-intrinsic.
#[test]
fn a_global_name_carries_the_intrinsic_id_of_its_text() {
    use crate::module::GlobalName;
    use crate::valuetracking::pattern::intrinsic_id_of_name;
    for text in ["llvm.smax.i32", "llvm.umin.i16", "llvm.memcpy.p0.p0.i32", "llvm.nosuch.i8", "printf", "llvm."] {
        let name = GlobalName::from(text.to_owned());
        assert_eq!(name.intrinsic_id(), intrinsic_id_of_name(text), "{text}");
    }
    assert_eq!(GlobalName::default().intrinsic_id(), None);
    assert!(GlobalName::from("llvm.smax.i32".to_owned()).intrinsic_id().is_some(), "premise: smax is an id");
}

/// `findValuesAffectedByCondition` visits each condition once: ten compares
/// joined by `and` (past the eight a `SmallPtrSet` keeps inline), the first
/// and the last of them twice, give each compared value once.
#[test]
fn affected_values_of_a_wide_condition_are_each_found_once() {
    let mut text = String::from("define void @f(");
    text += &(0..10).map(|i| format!("i8 %x{i}")).collect::<Vec<_>>().join(", ");
    text += ") {\n";
    for i in 0..10 {
        text += &format!("  %c{i} = icmp eq i8 %x{i}, 0\n");
    }
    text += "  %a0 = and i1 %c0, %c0\n";
    for i in 1..10 {
        text += &format!("  %a{i} = and i1 %a{}, %c{i}\n", i - 1);
    }
    text += "  %t = and i1 %c9, %a9\n  ret void\n}\n";
    let module = parse::module(&text).expect("parses");
    let layout = DataLayout::default();
    let function = module
        .globals
        .iter()
        .find_map(|global| match &global.kind {
            GlobalKind::Function(function) if !function.is_declaration() => Some(function),
            _ => None,
        })
        .expect("@f");
    let q = Query::new(&module, function, &layout);
    let cond = function
        .walk()
        .filter_map(|(_, inst)| function.instruction(inst).result)
        .last()
        .map(Operand::Value)
        .expect("%t");
    let mut found = Vec::new();
    find_values_affected_by_condition(&q, cond, false, &mut |v| found.push(v));
    assert_eq!(found.len(), 10, "{found:?}");
    let mut want: Vec<Operand> = function.parameters().iter().map(|&p| Operand::Value(p)).collect();
    found.sort_by_key(|v| format!("{v:?}"));
    want.sort_by_key(|v| format!("{v:?}"));
    assert_eq!(found, want);
}

fn skipped_walks() -> u32 {
    crate::valuetracking::query::SKIPPED_WALKS.with(std::cell::Cell::get)
}

/// The assumption cache walked every instruction of every function for a call
/// to `llvm.assume`, 1.0 M Ir over the 90 caches of one d_faces compile, where
/// the module declares none.
#[test]
fn a_module_that_declares_no_assume_has_its_bodies_left_unwalked() {
    let module = crate::parse::module(
        "declare i32 @g(i32)\ndefine i32 @f(i32 %x) {\n  %y = add i32 %x, 1\n  %z = call i32 @g(i32 %y)\n  ret i32 %z\n}\n",
    )
    .expect("parses");
    let crate::module::GlobalKind::Function(function) = &module.global(module.named("f").expect("@f")).kind else {
        unreachable!()
    };
    let before = skipped_walks();
    let cache = crate::valuetracking::AssumptionCache::new(&module, function);
    assert_eq!(skipped_walks() - before, 1, "no walk");
    assert!(cache.assumptions_for(crate::module::Operand::Value(function.parameters()[0])).is_empty());
}

/// What the skip must not do: lose an assume of a module that declares one.
#[test]
fn a_module_that_declares_an_assume_still_finds_it() {
    let module = crate::parse::module(
        "declare void @llvm.assume(i1)\ndefine i32 @f(i32 %x) {\n  %c = icmp ult i32 %x, 16\n  call void @llvm.assume(i1 %c)\n  ret i32 %x\n}\n",
    )
    .expect("parses");
    let crate::module::GlobalKind::Function(function) = &module.global(module.named("f").expect("@f")).kind else {
        unreachable!()
    };
    let before = skipped_walks();
    let cache = crate::valuetracking::AssumptionCache::new(&module, function);
    assert_eq!(skipped_walks() - before, 0, "walked");
    assert_eq!(cache.assumptions_for(crate::module::Operand::Value(function.parameters()[0])).len(), 1);
}

/// `intrinsic_id_of_name` compared the name with every intrinsic's (17,478
/// calls, 0.4 M Ir of string compare on d_faces). It probes once per `.`
/// and gives what the scan gave, for every name, with and without a suffix.
#[test]
fn test_an_intrinsic_is_found_by_probes_not_a_scan() {
    use crate::valuetracking::pattern::{INTRINSIC_NAMES, NAME_PROBES, intrinsic_id_of_name};
    let scan = |name: &str| {
        let name = name.strip_prefix("llvm.")?;
        INTRINSIC_NAMES
            .iter()
            .filter(|(base, _)| name.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')))
            .max_by_key(|(base, _)| base.len())
            .map(|(_, id)| *id)
    };
    for (base, _) in INTRINSIC_NAMES {
        for suffix in ["", ".i32", ".p0.i16", ".", "x", ".x.y.z"] {
            let text = format!("llvm.{base}{suffix}");
            assert_eq!(intrinsic_id_of_name(&text), scan(&text), "{text}");
        }
    }
    NAME_PROBES.with(|one| one.set(0));
    assert!(intrinsic_id_of_name("llvm.smax.i32").is_some());
    assert_eq!(NAME_PROBES.with(std::cell::Cell::get), 2);
}

/// `m_Intrinsic` resolved the intrinsic's name to an id before it asked
/// whether the value was a call: 14 probes for each of the 14 intrinsics
/// `foldICmpIntrinsicWithConstant` tries on an `add` (5.1 M Ir on jpeg_fixed).
/// A value that is not a call answers with no probe.
#[test]
fn test_an_intrinsic_match_on_a_non_call_probes_no_name() {
    use crate::module::{GlobalKind, Operand};
    use crate::valuetracking::pattern::{NAME_PROBES, intrinsic_call};
    let module = crate::parse::module("define i32 @f(i32 %a, i32 %b) {\n  %s = add i32 %a, %b\n  ret i32 %s\n}\n")
        .expect("parses");
    let layout = crate::datalayout::DataLayout::default();
    let GlobalKind::Function(function) = &module.global(module.named("f").expect("@f")).kind else { unreachable!() };
    let q = crate::valuetracking::Query::new(&module, function, &layout);
    let sum = function.walk().find_map(|(_, inst)| function.instruction(inst).result).map(Operand::Value).expect("%s");
    NAME_PROBES.with(|one| one.set(0));
    for base in ["llvm.abs", "llvm.bswap", "llvm.ctpop", "llvm.fshl"] {
        assert!(intrinsic_call(&q, sum, base).is_none());
    }
    assert_eq!(NAME_PROBES.with(std::cell::Cell::get), 0);
}

/// `willNotFreeBetween`: a thread fence between the assume and the context
/// may synchronize with a thread that frees (`maySynchronize`); MIR's copy
/// looked at calls only and said nothing frees.
#[test]
fn a_thread_fence_may_free_between_an_assume_and_its_context() {
    let free_between = |fence: &str| {
        let text = format!(
            "declare void @llvm.assume(i1)\n\ndefine void @f(ptr %p) {{\nb0:\n  call void @llvm.assume(i1 true)\n{fence}  ret void\n}}\n"
        );
        let module = parse::module(&text).expect("parses");
        let function =
            module.globals.iter().filter_map(|global| global.function()).find(|f| !f.is_declaration()).expect("@f");
        let layout = DataLayout::default();
        let q = Query::new(&module, function, &layout);
        let insts: Vec<_> = function.walk().map(|(_, inst)| inst).collect();
        let assume = insts[0];
        let ret = *insts.last().expect("ret");
        !super::context::will_not_free_between(&q, assume, ret)
    };
    assert!(!free_between(""), "premise: nothing between");
    assert!(free_between("  fence seq_cst\n"));
    assert!(!free_between("  fence syncscope(\"singlethread\") seq_cst\n"));
}
