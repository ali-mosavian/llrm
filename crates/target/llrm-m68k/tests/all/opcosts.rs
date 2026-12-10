//! `Machine::size_costs` was `OperationCosts::default()`: every operation one
//! byte (an instruction count), a store of a constant 1 where the instruction
//! is 8 bytes, a `lea` 1 where it is 4. Each class is now the encoder's length
//! of the instructions it becomes, and binutils agrees with the encoder.

use std::process::Command;

use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::{mc, opcosts};
use llrm_mir::target::Machine;

use crate::support;

#[test]
fn the_size_costs_are_bytes_not_one_per_operation() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let costs = opcosts::size_costs(cpu).expect("the forms encode");
        assert_eq!((costs.add, costs.shift, costs.load, costs.store), (2, 2, 4, 4), "{cpu:?}");
        assert_eq!((costs.store_immediate, costs.address, costs.call, costs.return_), (8, 4, 6, 2), "{cpu:?}");
    }
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let costs = opcosts::size_costs(cpu).unwrap();
        assert_eq!(
            (costs.branch, costs.argument, costs.pop, costs.function - llrm_m68k::opcosts::FUNCTION_RESIDUE_BYTES),
            (2, 2, 2, 4),
            "{cpu:?}: bra.b, a push, a pop, one saved register"
        );
        assert_eq!(
            (costs.float_add, costs.float_multiply, costs.float_divide),
            (34, 34, 34),
            "{cpu:?}: 4 words pushed, jsr, lea, 2 stores"
        );
        assert_eq!((costs.float_compare, costs.float_to_int), (26, 20), "{cpu:?}");
        assert_eq!((costs.float_load, costs.float_store), (8, 8), "{cpu:?}: two longs");
    }
    let wide = |cpu| opcosts::size_costs(cpu).map(|costs| (costs.multiply, costs.divide)).unwrap();
    assert_eq!(wide(Cpu::M68000), (12, 12), "two pushes, jsr and the cleanup");
    assert_eq!(wide(Cpu::M68020), (4, 4), "muls.l and divs.l");
}

#[test]
fn the_machine_prices_size_by_cpu() {
    let machine = |cpu| llrm_m68k::machine::M68kMachine { cpu };
    assert_eq!(machine(Cpu::M68000).size_costs().multiply, 12);
    assert_eq!(machine(Cpu::M68020).size_costs().multiply, 4);
    assert_eq!(machine(Cpu::M68020).size_costs().store_immediate, 8);
}

#[test]
fn binutils_assembles_every_form_to_the_length_the_encoder_gives() {
    let Some(root) = support::oracle_root() else { return };
    let tool = |name: &str| {
        let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-{name}"));
        command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
        command
    };
    for (cpu, flag) in [(Cpu::M68000, "-m68000"), (Cpu::M68020, "-m68020")] {
        for (class, form) in opcosts::forms(cpu) {
            let mut text: String = form.iter().map(|one| format!("{}\n", mc::print(one).unwrap())).collect();
            // `bra 2` is a branch to address 2 for the assembler: a short
            // branch over a `nop` is the form it sizes.
            if class == "branch" {
                text = "bra.b 1f\nnop\n1:\n".to_owned();
            }
            let source = support::unique_path("opcosts-s");
            let object = support::unique_path("opcosts-o");
            std::fs::write(&source, format!(".text\n{text}")).unwrap();
            let assembled = tool("as").arg(flag).arg("-o").arg(&object).arg(&source).output().unwrap();
            assert!(
                assembled.status.success(),
                "{cpu:?} {class}: {text}{}",
                String::from_utf8_lossy(&assembled.stderr)
            );
            let listing = tool("size").arg(&object).output().unwrap();
            let size: i64 = String::from_utf8_lossy(&listing.stdout)
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let mut encoded: i64 =
                form.iter().map(|one| llrm_m68k::encode::encode(one).unwrap().bytes.len() as i64).sum();
            if class == "branch" {
                encoded += 2;
            }
            assert_eq!(size, encoded, "{cpu:?} {class}: binutils {size} B, the encoder {encoded} B:\n{text}");
        }
    }
}

/// `size_costs` filled 15 of its fields; the others kept
/// `OperationCosts::default()`: a conditional branch counted 1 B (2 or 4), a
/// soft-float operation 1 B (about 34), so a function's estimate was half its
/// object. A field equal to its default must be one `opcosts::AT_DEFAULT` names
/// with a reason, and every name there must still be at its default.
#[test]
fn no_field_is_left_at_the_default_for_an_operation_the_encoder_sizes() {
    let fields = |costs: &llrm_mir::target::OperationCosts| -> Vec<(String, String)> {
        let text = format!("{costs:?}");
        let inner = text.split_once('{').unwrap().1.trim_end_matches(['}', ' ']);
        inner
            .split(", ")
            .map(|pair| {
                let (name, value) = pair.split_once(": ").unwrap();
                (name.trim().to_owned(), value.to_owned())
            })
            .collect()
    };
    let default = fields(&llrm_mir::target::OperationCosts::default());
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let ours = fields(&opcosts::size_costs(cpu).unwrap());
        let unpriced: Vec<&str> =
            default.iter().zip(&ours).filter(|(d, o)| d.1 == o.1).map(|(d, _)| d.0.as_str()).collect();
        let named: Vec<&str> = opcosts::AT_DEFAULT.iter().map(|(name, _)| *name).collect();
        let missing: Vec<&&str> = unpriced.iter().filter(|name| !named.contains(name)).collect();
        assert!(missing.is_empty(), "{cpu:?}: left at the default with no reason: {missing:?}");
        let stale: Vec<&&str> = named.iter().filter(|name| !unpriced.contains(name)).collect();
        assert!(stale.is_empty(), "{cpu:?}: named in AT_DEFAULT but priced: {stale:?}");
    }
}

/// `encode` looked the opcode's operand shapes up once per operand piece, each
/// a miss through every local table: memcmp and `encode` were 49% of matmul
/// -O2's compile instructions (1925 M, the pin's whole compile 365 M).
#[test]
fn encoding_an_instruction_looks_its_shape_up_once() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        for (class, form) in opcosts::forms(cpu) {
            for one in &form {
                let before = llrm_m68k::dagisel::local::text_lookups();
                let _ = llrm_m68k::encode::encode(one);
                let lookups = llrm_m68k::dagisel::local::text_lookups() - before;
                assert!(lookups <= 1, "{cpu:?} {class} {}: {lookups} lookups", one.opcode);
            }
        }
    }
}

/// `Machine::size_costs` re-encoded every operation form on each call, and the
/// loop unroller asks it once per instruction costed (`add_cost_recursively`):
/// 45% of matmul -O2's 1777 M compile instructions.
#[test]
fn the_operation_sizes_are_computed_once_per_cpu() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let machine = llrm_m68k::machine::M68kMachine { cpu };
        let first = format!("{:?}", machine.size_costs());
        let before = llrm_m68k::dagisel::local::text_lookups();
        let again = format!("{:?}", machine.size_costs());
        let lookups = llrm_m68k::dagisel::local::text_lookups() - before;
        assert_eq!(lookups, 0, "{cpu:?}: a repeat call looked {lookups} shapes up");
        assert_eq!(first, again);
    }
}

const WIDE_CALL: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n\
declare void @put(i64)\n\
define void @g(i64 %a) {\n  call void @put(i64 %a)\n  ret void\n}\n";

fn call_bytes(costs: &llrm_mir::target::OperationCosts) -> i64 {
    let module = llrm_m68k::driver::lowered_for(WIDE_CALL, Cpu::M68020, llrm_m68k::driver::Level::Os).unwrap();
    let layout = llrm_mir::datalayout::DataLayout::parse(module.datalayout.as_deref().unwrap()).unwrap();
    let (_, _, function) = module.functions().find(|(_, _, function)| !function.is_declaration()).unwrap();
    llrm_transforms::walk::function_bytes(&module, &layout, costs, function)
}

/// CALL-ARGS-SKIP read a call as "all but the first operand": the first
/// argument left out, the callee counted. One word per operand makes that the
/// same count as the exact read, so the flag moved no m68k estimate (0 of 2,328
/// corpus cells changed). `trial_costs` counts an `i64` as two words, where
/// the skipped read prices the callee's one: the control that the flag does
/// something.
#[test]
fn m68k_reads_a_calls_arguments_exactly() {
    let size = opcosts::size_costs(Cpu::M68020).unwrap();
    assert!(size.exact_call_arguments, "the m68k table reads the call as before (CALL-ARGS-SKIP)");
    let skipped = |costs: &llrm_mir::target::OperationCosts| llrm_mir::target::OperationCosts {
        exact_call_arguments: false,
        ..costs.clone()
    };
    assert_eq!(call_bytes(&size), call_bytes(&skipped(&size)), "one word per operand: both reads count alike");
    let trial = opcosts::trial_costs(Cpu::M68020).unwrap();
    assert!(call_bytes(&trial) > call_bytes(&skipped(&trial)), "an i64 argument is two words, the callee one");
}
