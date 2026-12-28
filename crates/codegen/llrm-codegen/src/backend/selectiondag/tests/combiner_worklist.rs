use super::super::dag_combiner::{CombineLevel, DagCombiner, NoCombines};
use super::*;

/// Each visit queued its operands again, so a DAG whose nodes share operands
/// was walked once per path, not once per node (`CombinedNodes`): a chain of
/// `add (n-1), (n-2)` has fib(n) paths, and a corpus unit (a chain
/// of calls sharing their chain and register nodes) never finished at -O2.
#[test]
fn a_dag_with_shared_operands_is_combined_once_per_node() {
    // node k = add (node k+1), (node k+2): the operands are the newer nodes
    // (what a replacement makes), so a visit finds them already visited.
    let combined = |count: usize| {
        let mut dag = dag();
        let placeholders: Vec<SDValue> = (0..count + 3).map(|j| dag.get_register(EVT::I32, 100 + j as u32)).collect();
        let nodes: Vec<SDValue> =
            (0..count).map(|k| dag.get_node(ISD::Add, EVT::I32, &[placeholders[k + 1], placeholders[k + 2]])).collect();
        for j in 1..count {
            dag.replace_all_uses_with(placeholders[j], nodes[j]);
        }
        dag.set_root(nodes[0]);
        let run = || DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).run();
        llrm_support::debug::work_of(run).1
    };
    let (small, large) = (combined(12), combined(24));
    // 3 times as it is, 350 where each path is walked.
    assert!(large < 10 * small, "{small} instructions for 12 nodes, {large} for 24");
}
