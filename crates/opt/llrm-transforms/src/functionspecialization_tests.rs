//! `FunctionSpecializer` over the pin's own tests
//! (`llvm/test/Transforms/FunctionSpecialization/*.ll`); each expected text is
//! what the pin's `opt -passes='ipsccp<func-spec>'` makes of the same module.

use std::rc::Rc;

use llrm_mir::program::Program;

use super::Options;
use crate::ipsccp::run_ipsccp_options;
use crate::testing::{parsed, printed};

/// A machine with x86-64's cost model, as the pin's tests run with a default
/// x86 triple.
struct X86Costs(Rc<llrm_x86::tti::X86>);

impl llrm_mir::target::Machine for X86Costs {
    fn tti(&self) -> Option<Rc<dyn llrm_mir::tti::Tti>> {
        Some(self.0.clone())
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        llrm_mir::target::Neutral.spaces()
    }

    fn foreign_span(
        &self,
        a: (i64, i64),
        b: (i64, i64),
        c: i64,
    ) -> Option<(i64, i64)> {
        llrm_mir::target::Neutral.foreign_span(a, b, c)
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        llrm_mir::target::Neutral.costs()
    }

    fn registers(&self) -> i64 {
        llrm_mir::target::Neutral.registers()
    }

    fn call_registers(&self) -> i64 {
        llrm_mir::target::Neutral.call_registers()
    }

    fn address_forms(&self) -> Vec<llrm_mir::target::AddressForm> {
        llrm_mir::target::Neutral.address_forms()
    }
}

/// `text` after `ipsccp<func-spec>` with `options`.
fn specialised(
    text: &str,
    options: Options,
) -> String {
    let mut module = parsed(text);
    let machine = X86Costs(Rc::new(llrm_x86::tti::X86::of_cpu("x86-64").unwrap()));
    Program::lend(&mut module, Rc::new(machine), |program| run_ipsccp_options(program, options)).expect("a program");
    printed(&module)
}

#[test]
fn test_function_specialization_ll_clones_compute_for_plus_and_minus() {
    let options = Options { min_function_size: 3, ..Options::default() };
    let text = specialised(include_str!("../tests/fs/function-specialization.ll"), options);
    assert!(text.contains("call i64 @compute.specialized.1(i64 %x, ptr @plus)"), "{text}");
    assert!(text.contains("call i64 @compute.specialized.2(i64 %x, ptr @minus)"), "{text}");
    assert!(text.contains("define internal i64 @compute.specialized.1(i64 %x, ptr %binop)"), "{text}");
    assert!(text.contains("call i64 @plus(i64 %x)"), "{text}");
    assert!(text.contains("call i64 @minus(i64 %x)"), "{text}");
}
