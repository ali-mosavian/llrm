use crate::context::ConstantKind;
use crate::module::{Module, Operand};
use crate::parse;

/// What `simplify_instruction` makes of `%r` in `@f(float %x, float %y)`:
/// `%x` for a value, the float, `poison`, `NaN`; None where it finds nothing.
fn simplified(body: &str) -> Option<String> {
    simplified_in(&format!("define float @f(float %x, float %y, i32 %k) {{\nb0:\n{body}  ret float %x\n}}\n"))
}

/// What `simplify_instruction` makes of `%r` in the module `text`'s `@f`.
fn simplified_in(text: &str) -> Option<String> {
    let text = text.to_owned();
    let mut module: Module = parse::module(&text).unwrap_or_else(|why| panic!("{why:?}\n{text}"));
    let id = module.named("f").expect("@f");
    let crate::module::GlobalKind::Function(function) = &module.globals[id.0 as usize].kind else {
        panic!("a function")
    };
    let function = function.clone();
    let inst = function
        .walk()
        .map(|(_, inst)| inst)
        .find(|&inst| function.instruction(inst).result.is_some_and(|r| function.value(r).name.as_deref() == Some("r")))
        .expect("%r");
    let found = crate::simplify::simplify_instruction_in(
        &mut module.context,
        &module.globals,
        &crate::datalayout::DataLayout::default(),
        None,
        &function,
        inst,
    )?;
    Some(match found {
        Operand::Value(value) => format!("%{}", function.value(value).name.clone().unwrap_or_default()),
        Operand::Constant(id) => match module.context.get(id).kind {
            ConstantKind::Poison => "poison".to_owned(),
            ConstantKind::Null | ConstantKind::Zero => "0.0".to_owned(),
            ConstantKind::Float(bits) => format!("{:?}", f32::from_bits(bits as u32)),
            ref other => format!("{other:?}"),
        },
        Operand::Block(_) => unreachable!("an instruction is never a block"),
    })
}

fn check(
    body: &str,
    expected: Option<&str>,
) {
    assert_eq!(simplified(body).as_deref(), expected, "{body}");
}

/// `fmul float 1.0, %x` was left as it was (#2246).
#[test]
fn a_multiply_by_one_is_the_other_operand() {
    check("  %r = fmul float 1.0, %x\n", Some("%x"));
    check("  %r = fmul float %x, 1.0\n", Some("%x"));
    check("  %r = fmul float %x, %y\n", None);
    check("  %r = fdiv float %x, 1.0\n", Some("%x"));
}

#[test]
fn constants_fold_in_nearest_even() {
    check("  %r = fadd float 1.5, 2.5\n", Some("4.0"));
    check("  %r = fsub float 1.5, 2.5\n", Some("-1.0"));
    check("  %r = fmul float 3.0, 2.0\n", Some("6.0"));
    check("  %r = fdiv float 1.0, 4.0\n", Some("0.25"));
    check("  %r = frem float 5.5, 2.0\n", Some("1.5"));
    check("  %r = fdiv float 1.0, 3.0\n", Some("0.33333334"));
}

#[test]
fn additive_zeros_need_the_sign_of_zero() {
    check("  %r = fadd float %x, -0.0\n", Some("%x"));
    check("  %r = fadd float %x, 0.0\n", None);
    check("  %r = fadd nsz float %x, 0.0\n", Some("%x"));
    check("  %r = fsub float %x, 0.0\n", Some("%x"));
    check("  %r = fsub float %x, -0.0\n", None);
    check("  %r = fsub nsz float %x, -0.0\n", Some("%x"));
}

#[test]
fn nan_operands_propagate_and_undef_is_nan() {
    check("  %r = fadd float %x, 0x7FF8000000000000\n", Some("NaN"));
    check("  %r = fmul float undef, %x\n", Some("NaN"));
    check("  %r = fadd nnan float %x, undef\n", Some("poison"));
    check("  %r = fadd ninf float %x, 0x7FF0000000000000\n", Some("poison"));
    check("  %r = fadd float %x, poison\n", Some("poison"));
}

#[test]
fn multiply_by_zero_wants_nnan_and_nsz() {
    check("  %r = fmul float %x, 0.0\n", None);
    check("  %r = fmul nnan nsz float %x, 0.0\n", Some("0.0"));
    check("  %r = fmul nnan float %x, 0.0\n", None);
}

/// `0.0 * (uitofp n)` was kept: x_horner's first Horner step stayed
/// `fldz; fmul` in the unrolled loop, where the pin folds it to the constant.
#[test]
fn a_finite_non_negative_value_times_zero_is_the_zero() {
    let value = "  %n = fptoui float %x to i32\n  %u = uitofp i32 %n to float\n";
    check(&format!("{value}  %r = fmul float %u, 0.0\n"), Some("0.0"));
    check(&format!("{value}  %r = fmul float 0.0, %u\n"), Some("0.0"));
    check(&format!("{value}  %m = fsub float 0.0, %u\n  %r = fmul float %m, 0.0\n"), None);
    check("  %r = fmul float %x, 0.0\n", None);
}

#[test]
fn negations_cancel_under_nnan() {
    check("  %n = fneg float %x\n  %r = fadd nnan float %x, %n\n", Some("0.0"));
    check("  %n = fneg float %x\n  %r = fadd float %x, %n\n", None);
    check("  %r = fsub nnan float %x, %x\n", Some("0.0"));
    check("  %r = fsub float %x, %x\n", None);
    check("  %n = fneg float %x\n  %r = fneg float %n\n", Some("%x"));
    check("  %n = fneg float %x\n  %r = fsub float -0.0, %n\n", Some("%x"));
    check("  %n = fsub float 0.0, %x\n  %r = fdiv nnan float %n, %x\n", Some("-1.0"));
    // The pin's m_FNegNSZ is `fsub +-0.0, X`, not the `fneg` instruction.
    check("  %n = fneg float %x\n  %r = fdiv nnan float %n, %x\n", None);
}

#[test]
fn reassociation_needs_reassoc_and_nsz() {
    check("  %d = fsub float %x, %y\n  %r = fadd reassoc nsz float %d, %y\n", Some("%x"));
    check("  %d = fsub float %x, %y\n  %r = fadd nsz float %d, %y\n", None);
    check("  %a = fadd float %x, %y\n  %r = fsub reassoc nsz float %a, %y\n", Some("%x"));
    check("  %m = fmul float %x, %y\n  %r = fdiv reassoc nnan float %m, %y\n", Some("%x"));
    check("  %r = fdiv nnan float %x, %x\n", Some("1.0"));
    check("  %r = fdiv nnan ninf float %x, 0.0\n", Some("poison"));
    check("  %r = frem nnan float 0.0, %x\n", Some("0.0"));
    check("  %r = frem nnan float -0.0, %x\n", Some("-0.0"));
}

/// `fcmp olt double C1, C2` stayed an instruction through the whole O2
/// pipeline (zz_f): InstSimplify had no `fcmp` case, so nothing ever asked
/// the constant folder. A NaN is unordered, an undef is chosen to be one.
#[test]
fn a_compare_of_constants_folds() {
    check("  %r = fcmp olt float 1.0, 2.0\n", Some("Int(1)"));
    check("  %r = fcmp ogt float 1.0, 2.0\n", Some("Int(0)"));
    check("  %r = fcmp olt float 1.0, 0x7FF8000000000000\n", Some("Int(0)"));
    check("  %r = fcmp ult float 1.0, 0x7FF8000000000000\n", Some("Int(1)"));
    check("  %r = fcmp ult float %x, undef\n", Some("Int(1)"));
    check("  %r = fcmp olt float %x, undef\n", Some("Int(0)"));
    check("  %r = fcmp olt float %x, poison\n", Some("poison"));
    check("  %r = fcmp true float %x, %y\n", Some("Int(1)"));
    check("  %r = fcmp olt float %x, %y\n", None);
}

/// `fcmp uno (sitofp n), (sitofp n)` stayed a compare: an integer converted
/// to a float is never a NaN, so `uno` is false and `ord` true (sfm16_float_i2f
/// ran an fcom/fnstsw/sahf on every canon test, 18026 vs 11615 clk).
#[test]
fn ord_and_uno_of_values_known_never_nan_fold() {
    let conv = "  %c = sitofp i32 %k to float\n";
    check(&format!("{conv}  %r = fcmp uno float %c, %c\n"), Some("Int(0)"));
    check(&format!("{conv}  %r = fcmp ord float %c, %c\n"), Some("Int(1)"));
    check(&format!("{conv}  %r = fcmp uno float %c, %x\n"), None);
    check("  %r = fcmp uno float %x, 0x7FF8000000000000\n", Some("Int(1)"));
}

/// `fcmp ole x, x` and the like stayed compares at run time: the fold of a
/// value against itself, a NaN on the right, `nnan ord`/`uno`, and a constant
/// on the left moving right were all missing. A NaN is unordered, so `x ord x`
/// and `x oeq x` are not folded.
#[test]
fn a_compare_of_a_value_with_itself_or_a_nan_folds() {
    check("  %r = fcmp ueq float %x, %x\n", Some("Int(1)"));
    check("  %r = fcmp ule float %x, %x\n", Some("Int(1)"));
    check("  %r = fcmp olt float %x, %x\n", Some("Int(0)"));
    check("  %r = fcmp one float %x, %x\n", Some("Int(0)"));
    check("  %r = fcmp oeq float %x, %x\n", None);
    check("  %r = fcmp ord float %x, %x\n", None);
    check("  %r = fcmp nnan ord float %x, %y\n", Some("Int(1)"));
    check("  %r = fcmp nnan uno float %x, %y\n", Some("Int(0)"));
    check("  %r = fcmp olt float %x, 0x7FF8000000000000\n", Some("Int(0)"));
    check("  %r = fcmp ult float 0x7FF8000000000000, %x\n", Some("Int(1)"));
    check("  %r = fcmp olt float 1.0, %x\n", None);
}

/// What InstSimplify makes of `%r` in an `x86_fp80` function: the constant's
/// kind, or none.
fn extended(body: &str) -> Option<ConstantKind> {
    let text = format!("define x86_fp80 @f(x86_fp80 %x) {{\nb0:\n{body}  ret x86_fp80 %x\n}}\n");
    let mut module: Module = parse::module(&text).unwrap_or_else(|why| panic!("{why:?}\n{text}"));
    let id = module.named("f").expect("@f");
    let crate::module::GlobalKind::Function(function) = &module.globals[id.0 as usize].kind else {
        panic!("a function")
    };
    let function = function.clone();
    let inst = function
        .walk()
        .map(|(_, inst)| inst)
        .find(|&inst| function.instruction(inst).result.is_some_and(|r| function.value(r).name.as_deref() == Some("r")))
        .expect("%r");
    let found = crate::simplify::simplify_instruction_in(
        &mut module.context,
        &module.globals,
        &crate::datalayout::DataLayout::default(),
        None,
        &function,
        inst,
    )?;
    match found {
        Operand::Constant(id) => Some(module.context.get(id).kind.clone()),
        _ => None,
    }
}

/// 0.00005 times 10000 is 0.5 + 2.4e-17: 442 steps of 2^-64 above the tie
/// with a 64-bit significand, exactly 0.5 with a double's. An `x86_fp80`
/// product was left to run, and `fist` of the double product is 0 where BC
/// prints .0001 (`currency_tie_pds71`). The fold keeps the 64 bits, and a
/// value no double holds is a `Float80`.
#[test]
fn an_x87_product_keeps_its_64_bit_significand() {
    // The doubles 5.0e-05 and 1.0e+04, as hex: a decimal `x86_fp80` is the
    // extended value nearest the text.
    let Some(ConstantKind::Float80(bits)) = extended("  %r = fmul x86_fp80 0x3F0A36E2EB1C432D, 0x40C3880000000000\n")
    else {
        panic!("a value no double holds")
    };
    let half = 0x3ffe_8000_0000_0000_0000_u128;
    assert!(bits > half && bits < half + 1000, "{bits:#x}");
}

/// A sum a double holds is the double: one value, one constant.
#[test]
fn an_x87_sum_a_double_holds_is_that_double() {
    assert_eq!(extended("  %r = fadd x86_fp80 1.5, 2.5\n"), Some(ConstantKind::Float(4.0f64.to_bits())));
}

/// `0xK` text parses to the 80 bits it prints from, and to the double's kind
/// when a double holds the value: printing a `Float80` gave text the parser
/// refused.
#[test]
fn an_x87_literal_round_trips() {
    let half_plus = "0xK3FFE8000000000000010";
    let text = format!(
        "define x86_fp80 @f(x86_fp80 %x) {{\nb0:\n  %r = fadd x86_fp80 {half_plus}, 0.0\n  ret x86_fp80 %x\n}}\n"
    );
    let module: Module = parse::module(&text).unwrap_or_else(|why| panic!("{why:?}"));
    assert!(crate::print::module(&module).contains(half_plus));
    assert!(parse::module(&text.replace(half_plus, "0xK3FFF8000000000000000")).is_ok());
}

/// `(x + 0.0) + 0.0`: a sum with a +0.0 operand is never -0.0, so the second
/// add is the first. The fold answered for constants alone.
#[test]
fn a_sum_with_positive_zero_plus_positive_zero_is_that_sum() {
    check("  %t = fadd float %x, 0.0\n  %r = fadd float %t, 0.0\n", Some("%t"));
}

/// A fixed vector of constants folded to nothing: `fadd <2 x float>` of two
/// constant vectors stayed an instruction, so the vector loop's constants
/// were never folded.
#[test]
fn constant_vectors_fold_lane_by_lane() {
    let folded = simplified(
        "  %r = fadd <2 x float> <float 1.5, float 2.5>, <float 2.5, float 1.5>\n  %v = extractelement <2 x float> %r, i32 0\n",
    );
    assert!(folded.is_some_and(|text| text.starts_with("Aggregate")), "a vector fadd of constants did not fold");
}

/// A BASIC assignment rounds what it stores (`fpround`); one of a value its
/// type holds exactly cost a store and a load each (QB -Os m16 +1748 B with
/// every rounding kept).
#[test]
fn a_rounding_of_a_value_its_type_holds_exactly_is_dropped() {
    let load = "  %p = alloca float\n  %a = load float, ptr %p\n";
    check(&format!("{load}  %r = fpround float %a to float\n"), Some("%a"));
    check(&format!("{load}  %n = fneg float %a\n  %r = fpround float %n to float\n"), Some("%n"));
    check(&format!("{load}  %d = fpext float %a to double\n  %r = fpround double %d to double\n"), Some("%d"));
    check("  %n = trunc i32 %k to i16\n  %a = sitofp i16 %n to float\n  %r = fpround float %a to float\n", Some("%a"));
    check("  %a = sitofp i32 %k to float\n  %r = fpround float %a to float\n", None);
    check("  %r = fpround float %x to float\n", None);
    check(&format!("{load}  %s = fadd float %a, %a\n  %r = fpround float %s to float\n"), None);

    // An accumulator: a phi with arithmetic on its cycle keeps its rounding.
    let loop_of = |next: &str| {
        format!(
            "define float @f(float %x, float %y, i32 %k) {{\nb0:\n  %p = alloca float\n  %a = load float, ptr %p\n  br label %b1\nb1:\n  %s = phi float [ %a, %b0 ], [ %n, %b1 ]\n  %r = fpround float %s to float\n  {next}\n  %c = fcmp olt float %n, %y\n  br i1 %c, label %b1, label %b2\nb2:\n  ret float %r\n}}\n"
        )
    };
    assert_eq!(simplified_in(&loop_of("%n = fadd float %r, %x")), None);
    assert_eq!(simplified_in(&loop_of("%n = fneg float %r")).as_deref(), Some("%s"));
}
