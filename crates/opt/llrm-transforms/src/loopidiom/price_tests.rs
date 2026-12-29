//! The prices of a loop and its string, and what each judge takes.

use llrm_mir::target::{Machine, OperationCosts};

use super::{Cost, InlineFills, Judge, Prices};

const LOOPED: Cost = Cost { bytes: 24, clocks: 500 };

/// At -Os the fill price traded bytes for clocks: a fill longer than its loop
/// was taken where it ran faster, and a shorter one refused where it ran
/// slower (corpus module and lru, 12 bytes a fill against loops of 24 and 42).
/// Bytes decide at -Os; the speed levels keep the rate.
#[test]
fn at_size_the_bytes_of_a_fill_decide_not_its_clocks() {
    let takes = |bytes, clocks| Judge::Bytes.takes(Cost { bytes, clocks }, LOOPED);
    assert!(takes(23, 1_000_000), "a shorter fill is refused for clocks");
    assert!(!takes(25, 1), "a longer fill is bought with clocks");
    assert!(takes(24, 500) && !takes(24, 501), "clocks break a tie");
}

/// lru's init at m16: the loop of two word stores is 5 bytes over the `rep
/// stosb` the pin makes of it and 87 clocks under it, 17 clocks a byte against
/// a rate of 10.
#[test]
fn a_fill_that_saves_five_bytes_for_87_clocks_is_not_worth_it() {
    let takes = |clocks| Judge::Rate(10_000).takes(Cost { bytes: 19, clocks }, LOOPED);
    assert!(!takes(587));
    assert!(takes(548), "48 clocks for 5 bytes pay");
    assert!(Judge::Rate(10_000).takes(Cost { bytes: 1000, clocks: 0 }, Cost { clocks: 100_000, ..LOOPED }));
}

/// Without a rate neither metric may grow; where the target leaves fills to the
/// pin, one the pin does not make is worth its clocks alone.
#[test]
fn a_target_without_a_rate_takes_no_growth_and_the_pins_rule_reads_clocks() {
    for (bytes, clocks, neither, pin) in [(24, 500, true, false), (25, 400, false, true), (10, 501, false, false)] {
        let string = Cost { bytes, clocks };
        assert_eq!((Judge::Neither.takes(string, LOOPED), Judge::Clocks.takes(string, LOOPED)), (neither, pin));
    }
}

fn inline(
    word: u32,
    costs: &OperationCosts,
    bytes: i64,
) -> InlineFills {
    let layout = llrm_mir::datalayout::DataLayout::parse(&format!("e-p:{word}:{word}")).expect("a layout");
    InlineFills::of(&layout, costs, bytes)
}

/// A constant fill was priced at the register store's bytes; its immediate
/// stores encode longer, so lru -Os m32 took nine stores for a seven-trip loop.
#[test]
fn inline_fill_stores_are_priced_as_immediate_stores() {
    let prices = OperationCosts { store: 6, store_immediate: 10, prefix: 1, ..Default::default() };
    assert_eq!(inline(16, &prices, 8).price(&prices), 2 * (10 + 1));
}

/// Flat code stores a dword with no operand-size prefix: the inline fill of
/// 64 bytes was priced 16 x (store + prefix), +60% of its clocks, which the
/// clock gate read as a loop that costs more than `rep stos` (fill_nest -O2
/// at x86_32-dos priced 42 clocks a trip for 26).
#[test]
fn a_flat_dword_store_is_priced_without_the_prefix() {
    let prices = OperationCosts { store_immediate: 1, prefix: 1, ..Default::default() };
    assert_eq!((inline(32, &prices, 64).price(&prices), inline(16, &prices, 64).price(&prices)), (16, 32));
}

/// A target that stores 16 bytes at once zeroes 48 in three stores, not twelve
/// dwords (x86-64 nbody_fixed: the fill was refused beside computed stores).
#[test]
fn an_inline_fill_is_counted_in_the_targets_widest_stores() {
    let wide = OperationCosts { store_immediate: 1, memset_store: 16, ..Default::default() };
    assert_eq!((inline(32, &wide, 48).stores(), inline(32, &wide, 55).stores()), (3, 6));
}

/// A copy priced on the DOS target's tables: seven known words under -Os are
/// four loads and four stores, as large as they are, where `rep movs` grew
/// lru.nib by 39 bytes; running down is never cheaper than running up.
#[test]
fn a_copy_of_a_few_words_is_loads_and_stores() {
    let dos = llrm_x86_m16::Dos::default();
    let (clocks, size) = (dos.costs(), dos.size_costs());
    assert_eq!(super::copy_price(&size, 14, false), 4 * (size.load + size.store));
    assert!(super::copy_price(&clocks, 80, true) >= super::copy_price(&clocks, 80, false));
}

/// A dword stored by a trip was one store whatever stores it: z80 -O2 kept a
/// loop over a word and a dword array for its two `ldir` (pattern_fill.c +17
/// B), and m16's prefix was charged to the fill alone.
#[test]
fn a_trips_wide_store_is_priced_in_the_targets_own_stores() {
    let costs = OperationCosts { store: 10, prefix: 1, ..Default::default() };
    let trip = |pointer: u32, native: &str| {
        let text = format!(
            "target datalayout = \"e-p:{pointer}:{pointer}-{native}\"\n\ndefine void @f(ptr %p) {{\nb0:\n  \
             store i32 0, ptr %p\n  ret void\n}}\n"
        );
        let mut module = crate::testing::parsed(&text);
        let function = crate::testing::f(&mut module).clone();
        let layout =
            llrm_mir::datalayout::DataLayout::parse(module.datalayout.as_deref().expect("one")).expect("parses");
        let prices =
            Prices { bytes: costs.clone(), clocks: costs.clone(), callees: &Default::default(), judge: Judge::Bytes };
        prices.looped(&module.context, &layout, &function, &function.layout()[..1], Some(1)).bytes
    };
    let flat = trip(32, "n8:16:32");
    assert_eq!((trip(16, "n8:16") - flat, trip(16, "n8:16:32") - flat), (11, 1), "a store and a prefix; a prefix");
}
