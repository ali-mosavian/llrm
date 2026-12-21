//! An `x86_fp80` as the three words of the 68881's 12-byte image
//! (`F80Image::ExponentPadMantissa`), and back: the one place that splits and
//! joins an `f80`'s softened `i80` bits for a word load or store
//! (`legalize_types`) and for a routine's stack arguments (a big-endian
//! target's `makeLibCall`).
//!
//! # Example
//! The `i80` is the sign and 15-bit exponent above the 64-bit mantissa. Its
//! words, first at the lowest address: the exponent word over a zero pad, the
//! mantissa's high and its low word.
//! `1.0L` is `0x3FFF_8000000000000000`, the words `0x3FFF0000`, `0x80000000`,
//! `0`.
//!
//! # Runs
//! Three shifts and truncates (a join: three zero-extends, shifts and `or`s).
//! The shift amounts have the value's type, as a target that
//! `ShiftAmount::ByValue` has them.

use super::dag::{MemInfo, SDValue, SelectionDAG};
use super::isd::ISD;
use super::mvt::EVT;

/// The `i80` of an `f80`'s bits.
pub fn bits_type() -> EVT {
    EVT::integer(80)
}

/// The words of the image of `bits` (an `i80`), `i32` each.
pub fn image_words(
    dag: &mut SelectionDAG,
    bits: SDValue,
) -> [SDValue; 3] {
    let int = bits_type();
    let word = |dag: &mut SelectionDAG, count: u128| {
        let by = dag.get_constant(count, int);
        let moved = dag.get_node(ISD::Srl, int, &[bits, by]);
        dag.get_node(ISD::Truncate, EVT::I32, &[moved])
    };
    // the sign and exponent are bits 79..64: the top half of the first word
    let sign_exponent = word(dag, 48);
    let mask = dag.get_constant(0xFFFF_0000, EVT::I32);
    [
        dag.get_node(ISD::And, EVT::I32, &[sign_exponent, mask]),
        word(dag, 32),
        dag.get_node(ISD::Truncate, EVT::I32, &[bits]),
    ]
}

/// The `i80` of the image `words` (the pad of the first word is dropped).
pub fn from_image_words(
    dag: &mut SelectionDAG,
    words: [SDValue; 3],
) -> SDValue {
    let int = bits_type();
    let sixteen = dag.get_constant(16, EVT::I32);
    let sign_exponent = dag.get_node(ISD::Srl, EVT::I32, &[words[0], sixteen]);
    let mut joined = None;
    for (word, shift) in [(sign_exponent, 64), (words[1], 32), (words[2], 0)] {
        let mut part = dag.get_node(ISD::ZeroExtend, int, &[word]);
        if shift != 0 {
            let by = dag.get_constant(shift, int);
            part = dag.get_node(ISD::Shl, int, &[part, by]);
        }
        joined = Some(match joined {
            None => part,
            Some(rest) => dag.get_node(ISD::Or, int, &[rest, part]),
        });
    }
    joined.expect("three words")
}

/// The `i80` of the image whose words are at `at`, each loaded as `word` on
/// `chain`; and the chain after the three loads.
pub fn load_image(
    dag: &mut SelectionDAG,
    chain: SDValue,
    at: [SDValue; 3],
    word: MemInfo,
) -> (SDValue, SDValue) {
    let loads = at.map(|place| dag.get_load(EVT::I32, chain, place, word));
    let chains = dag.get_token_factor(&loads.map(|load| SDValue { node: load.node, res: 1 }));
    (from_image_words(dag, loads), chains)
}
