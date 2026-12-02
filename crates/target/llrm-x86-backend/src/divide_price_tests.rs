use super::dag_function::{MulClocks, divide_product_clocks};

/// A remainder's `q * d` was priced by the clock search (`cheapest_chain`:
/// `x * 6` 2 clocks, `x * 7` 2, `x * 11` 2) and not by what `combineMul` emits
/// (`x * 6` a `lea` and a shift, 3; `x * 7` a shift and a `sub`, 3; `x * 11` a
/// `lea`, a shift and an add, 4). Where it emits an `imul` (1000 with no clock
/// chain) the price is that `imul`'s.
///
/// Symptom before: a divide by a constant whose product is x*6 priced the chain
/// at 2 clocks (the old search) while the node emits 3, so the magic multiply
/// was chosen on a price the emitted code did not have.
#[test]
fn a_divides_product_is_priced_as_the_nodes_combine_mul_emits() {
    let cpu =
        llrm_codegen::backend::cpu::tuned_for(&llrm_x86_m32::M32, "486", false).expect("m32 states a 486").clone();
    let costs = cpu.target().costs();
    let clocks = MulClocks { multiply: costs.multiply, shift: costs.shift, add: costs.add };
    assert_eq!((costs.shift, costs.add), (2, 1), "the 486 sheet");
    for chains in [true, false] {
        let price = |factor| divide_product_clocks(&cpu, clocks, factor, 32, chains);
        assert_eq!(price(6), 3, "x * 6, chains {chains}");
        assert_eq!(price(7), 3, "x * 7, chains {chains}");
        assert_eq!(price(11), 4, "x * 11, chains {chains}");
    }
    let imul = llrm_codegen::backend::arithmetic::immediate_multiply(&cpu, 1000).expect("a price");
    assert_eq!(
        divide_product_clocks(&cpu, clocks, 1000, 32, false),
        imul,
        "x * 1000 is an imul where no chain is emitted"
    );
}
