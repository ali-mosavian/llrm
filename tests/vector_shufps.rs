//! A shuffle of one `<4 x float>` and a splat of a float went through the
//! stack on x86-64, a lane at a time (`movss` to a slot four times, then a
//! reload: the `scalar * row` of an SLP loop); the pin has `shufps`
//! (`lowerV4F32Shuffle`), 4 instructions with the store and `ret`. The output
//! is the pin's clang at -O2 (d1106deb71cc, `clang -O2 a.c && ./a.out`).

mod common;

use common::vector_asm::{instructions, listing, output};

const SOURCE: &str = include_str!("vector_shufps.c");

#[test]
fn a_shuffle_of_one_vector_of_floats_is_one_shufps() {
    let listing = listing(SOURCE);
    // The low pair twice is one unpack (the pin: `movlhps`).
    for (name, one) in [("reverse", "shufps"), ("splat_lane", "shufps"), ("low_pairs", "unpcklpd"), ("mixed", "shufps")]
    {
        let body = instructions(&listing, name);
        let text = body.join("\n");
        assert!(text.contains(one), "{name}:\n{text}");
        assert!(body.len() <= 4, "{name} is {} instructions:\n{text}", body.len());
    }
}

#[test]
fn a_splat_of_a_float_is_shufps_not_stack_traffic() {
    let listing = listing(SOURCE);
    for name in ["scale", "splat_sum"] {
        let body = instructions(&listing, name);
        let text = body.join("\n");
        assert!(text.contains("shufps xmm0, xmm0, 0"), "{name}:\n{text}");
        assert!(!text.contains("rsp"), "{name} uses the stack:\n{text}");
        assert!(body.len() <= 4, "{name} is {} instructions:\n{text}", body.len());
    }
}

#[test]
fn a_float_shuffle_gives_the_pins_lanes() {
    if let Some(printed) = output(SOURCE) {
        assert_eq!(
            printed,
            "-4.0625 3.125 -2.25 1.5 3.125 3.125 3.125 3.125 1.5 -2.25 1.5 -2.25 -2.25 1.5 -4.0625 -4.0625 \
             3.75 -5.625 7.8125 -10.1562 1.75 1.75 1.75 1.75 \n"
        );
    }
}
