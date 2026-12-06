//! Function specialisation. A translation of LLVM's
//! [`FunctionSpecialization.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp)
//! (d1106deb71cc): inside IPSCCP, a function called with a constant for an
//! argument it was not proven to have is cloned for that constant when the
//! constant folds enough of the body away to pay for the copy.
//!
//! # How it works
//! After the module solve, [`FunctionSpecializer::run`] takes each candidate
//! function (a body of at least `funcspec-min-function-size` instructions
//! that the solve reached) and each call to it that passes a constant for an
//! overdefined argument. The calls that pass the same constants make one
//! candidate specialisation, scored by the code size and latency the constants
//! fold away ([`InstCostVisitor`]) and by the inlining an indirect call
//! becoming direct allows. The best `candidates * funcspec-max-clones` are
//! cloned, their calls redirected, and the solve resumed on the clones with
//! the argument known.
//!
//! ```text
//!  f(p, 4) f(q, 4)  ==>  f.specialized.1(p) f.specialized.1(q)   (x = 4 inside)
//! ```
//!
//! # Example
//! `define i32 @f(i32 %x, i32 %y)` called as `f(%a, 4)` and `f(%b, 4)` with
//! `%x` overdefined and `%y` the constant 4: the body folds with `%y` = 4, so
//! the calls go to `@f.specialized.1(%a)` and `@f.specialized.1(%b)`. The pass
//! is off here; what the constants save is checked by the unit tests of
//! [`crate::instcostvisitor`] against the pin.
//!
//! # DEVIATEs
//! None yet; see the module's tests for what is ported.
//!
//! # See also
//! - Uses: [`crate::sccpsolver`]
//! - Used by: [`crate::ipsccp`]

/// The `cl::opt`s of the pass, with the pin's defaults.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Options {
    /// `force-specialization`.
    pub force: bool,
    /// `funcspec-max-clones`.
    pub max_clones: u32,
    /// `funcspec-max-discovery-iterations`.
    pub max_discovery_iterations: u32,
    /// `funcspec-max-incoming-phi-values`.
    pub max_incoming_phi_values: u32,
    /// `funcspec-max-block-predecessors`.
    pub max_block_predecessors: u32,
    /// `funcspec-min-function-size`.
    pub min_function_size: u32,
    /// `funcspec-max-codesize-growth`.
    pub max_code_size_growth: u32,
    /// `funcspec-min-codesize-savings`, percent.
    pub min_code_size_savings: u32,
    /// `funcspec-min-latency-savings`, percent.
    pub min_latency_savings: u32,
    /// `funcspec-min-inlining-bonus`, percent.
    pub min_inlining_bonus: u32,
    /// `funcspec-on-address`.
    pub on_address: bool,
    /// `funcspec-for-literal-constant`.
    pub literal_constant: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            force: false,
            max_clones: 3,
            max_discovery_iterations: 100,
            max_incoming_phi_values: 8,
            max_block_predecessors: 2,
            min_function_size: 500,
            max_code_size_growth: 3,
            min_code_size_savings: 20,
            min_latency_savings: 20,
            min_inlining_bonus: 300,
            on_address: false,
            literal_constant: true,
        }
    }
}

/// The indexes of the `count` best specialisations of `scores`, in the order
/// the pin creates them: libstdc++'s heap of the best `count`, each later
/// candidate pushed and the worst popped (`FunctionSpecializer::run`). The
/// order names the clones (`.specialized.N`), so it is the library's, not
/// "sorted".
pub fn best_specs(
    scores: &[u32],
    count: usize,
) -> Vec<usize> {
    let count = count.min(scores.len());
    let mut best: Vec<usize> = (0..count).collect();
    if scores.len() > count {
        best.push(0);
        let less = |a: usize, b: usize| {
            if scores[a] != scores[b] { scores[a] > scores[b] } else { a > b }
        };
        make_heap(&mut best[..count], &less);
        for index in count..scores.len() {
            best[count] = index;
            push_heap(&mut best, &less);
            pop_heap(&mut best, &less);
        }
        best.truncate(count);
    }
    best
}

/// `std::__adjust_heap`.
fn adjust_heap(
    heap: &mut [usize],
    hole: usize,
    len: usize,
    value: usize,
    less: &dyn Fn(usize, usize) -> bool,
) {
    let top = hole;
    let mut hole = hole;
    let mut child = hole;
    while child < len.saturating_sub(1) / 2 {
        child = 2 * (child + 1);
        if less(heap[child], heap[child - 1]) {
            child -= 1;
        }
        heap[hole] = heap[child];
        hole = child;
    }
    if len & 1 == 0 && child == (len - 2) / 2 {
        child = 2 * (child + 1);
        heap[hole] = heap[child - 1];
        hole = child - 1;
    }
    // `std::__push_heap`.
    let mut parent = hole.wrapping_sub(1) / 2;
    while hole > top && less(heap[parent], value) {
        heap[hole] = heap[parent];
        hole = parent;
        parent = hole.wrapping_sub(1) / 2;
    }
    heap[hole] = value;
}

/// `std::make_heap`.
fn make_heap(
    heap: &mut [usize],
    less: &dyn Fn(usize, usize) -> bool,
) {
    let len = heap.len();
    if len < 2 {
        return;
    }
    let mut parent = (len - 2) / 2;
    loop {
        let value = heap[parent];
        adjust_heap(heap, parent, len, value, less);
        if parent == 0 {
            return;
        }
        parent -= 1;
    }
}

/// `std::push_heap`: the last element joins the heap before it.
fn push_heap(
    heap: &mut [usize],
    less: &dyn Fn(usize, usize) -> bool,
) {
    let mut hole = heap.len() - 1;
    let value = heap[hole];
    let mut parent = hole.wrapping_sub(1) / 2;
    while hole > 0 && less(heap[parent], value) {
        heap[hole] = heap[parent];
        hole = parent;
        parent = hole.wrapping_sub(1) / 2;
    }
    heap[hole] = value;
}

/// `std::pop_heap`: the top goes to the end.
fn pop_heap(
    heap: &mut [usize],
    less: &dyn Fn(usize, usize) -> bool,
) {
    let len = heap.len();
    if len < 2 {
        return;
    }
    let value = heap[len - 1];
    heap[len - 1] = heap[0];
    adjust_heap(heap, 0, len - 1, value, less);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// libstdc++ (`g++ -O0`, the pin's make/push/pop loop) orders the best
    /// `count` of these scores as below; a sorted or `BinaryHeap` order would
    /// name the clones differently.
    #[test]
    fn test_best_specs_follow_the_libstdcxx_heap_order() {
        let cases: [(&[u32], usize, &[usize]); 8] = [
            (&[4, 1, 4, 0, 3, 4, 2, 1, 5, 5, 5], 4, &[5, 8, 9, 10]),
            (&[4, 3, 3, 0, 1, 2, 0, 3, 1], 6, &[8, 1, 5, 7, 0, 2]),
            (&[1, 2, 1, 1, 2, 3, 3, 2, 0, 5, 4], 2, &[10, 9]),
            (&[0, 5, 1, 0], 2, &[2, 1]),
            (&[2, 0, 3, 5, 4, 2, 0, 4, 4, 5, 1, 2], 1, &[9]),
            (&[4, 5, 3, 5], 3, &[0, 1, 3]),
            (&[0, 2, 3, 4, 0, 3, 4, 4, 0], 1, &[7]),
            (&[5, 0, 4, 4, 2, 0, 3, 5, 2, 4, 1, 2], 5, &[2, 3, 9, 7, 0]),
        ];
        for (scores, count, expected) in cases {
            assert_eq!(best_specs(scores, count), expected, "scores {scores:?} keep {count}");
        }
    }
}
