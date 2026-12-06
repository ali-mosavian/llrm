use super::super::dag_combiner::{CombineLevel, NoCombines, combine};
use super::*;
use crate::backend::selectiondag::{MemBase, MemInfo};

fn info(mem_vt: EVT) -> MemInfo {
    MemInfo { mem_vt, align: 16, volatile: false, base: MemBase::Stack(1), ext: None, space: 0, ordering: None }
}

/// `(bitcast <4 x i32> (load <8 x i16> p))` whose load chain is read by the
/// next store stayed a cast: `visitBITCAST` counted the chain as a second use
/// of the load, so the cast never folded and `pshufd` took a `movaps` register
/// instead of the memory operand.
#[test]
fn a_cast_of_a_load_whose_chain_is_read_is_a_load() {
    let (words, dwords) = (EVT::Simple(MVT::V8I16), EVT::Simple(MVT::V4I32));
    let mut dag = dag();
    let ptr = dag.get_register(EVT::I32, 7);
    let entry = dag.entry_node();
    let load = dag.get_load(words, entry, ptr, info(words));
    let cast = dag.get_node(ISD::BitCast, dwords, &[load]);
    let chain = SDValue { node: load.node, res: 1 };
    let to = dag.get_register(EVT::I32, 8);
    let store = dag.get_store(chain, cast, to, info(dwords));
    dag.set_root(store);
    combine(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes);
    let stored = dag.operand(dag.get_root(), 1);
    assert_eq!((dag.opcode(stored), dag.value_type(stored)), (ISD::Load, dwords));
}

/// A load whose value another node reads stays: the cast is a second read.
#[test]
fn a_cast_of_a_load_with_a_second_reader_stays_a_cast() {
    let (words, dwords) = (EVT::Simple(MVT::V8I16), EVT::Simple(MVT::V4I32));
    let mut dag = dag();
    let ptr = dag.get_register(EVT::I32, 7);
    let entry = dag.entry_node();
    let load = dag.get_load(words, entry, ptr, info(words));
    let cast = dag.get_node(ISD::BitCast, dwords, &[load]);
    let chain = SDValue { node: load.node, res: 1 };
    let (to, again) = (dag.get_register(EVT::I32, 8), dag.get_register(EVT::I32, 9));
    let first = dag.get_store(chain, cast, to, info(dwords));
    let second = dag.get_store(first, load, again, info(words));
    dag.set_root(second);
    combine(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes);
    let stored = dag.operand(dag.operand(dag.get_root(), 0), 1);
    assert_eq!(dag.opcode(stored), ISD::BitCast);
}
