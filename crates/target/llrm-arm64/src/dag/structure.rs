//! `llvm.aarch64.neon.{ld,st}{2,3,4}`: the structure accesses the
//! InterleavedAccess pass and NEON C code make.
//!
//! # How it works
//! `AArch64DAGToDAGISel::Select` (`INTRINSIC_VOID`, `INTRINSIC_W_CHAIN`) picks
//! `SelectStore` / `SelectLoad`: the instruction reads or writes `N`
//! consecutive registers, which the pin makes one tuple register
//! (`createTuple`, `REG_SEQUENCE`).
//!
//! DEVIATE ARM64-STRUCT-RUN (owner arm64, exit 2027-01-15): no tuple register
//! class exists here. The vectors are copied into the fixed run `v16..v16+N-1`
//! before a store and out of it after a load, and the instruction names the
//! run; the copies are what the pin's `REG_SEQUENCE` coalesces away. Exit:
//! tuple register classes (`QQ`..`QQQQ`) in the DAG, the LIR and the
//! allocator.

use llrm_codegen::backend::selectiondag::target_calling::TargetIntrinsic;
use llrm_dagisel::addr::AddrDag;
use llrm_dagisel::dag::SDValue as PinValue;
use llrm_dagisel::generated::ids::{isd, mvt};
use llrm_dagisel::interp::Outcome;
use llrm_support::hash::HashMap;

use crate::mc::inst::Arrangement;

/// The first intrinsic id of the structure accesses: below it are the ids
/// other users of the hook may take.
const BASE: u32 = 0x4100;
const COUNTS: [&str; 3] = ["Two", "Three", "Four"];

/// A structure access by its instruction name (`ST3Threev16b`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Form {
    pub load: bool,
    pub count: u8,
    pub lanes: Arrangement,
}

/// `ST3Threev16b` and the like; none for any other name.
pub fn form_of(name: &str) -> Option<Form> {
    let (load, rest) = match (name.strip_prefix("LD"), name.strip_prefix("ST")) {
        (Some(rest), _) => (true, rest),
        (_, Some(rest)) => (false, rest),
        _ => return None,
    };
    let count = rest.as_bytes().first().filter(|digit| (b'2'..=b'4').contains(digit))? - b'0';
    let rest = rest[1..].strip_prefix(COUNTS[usize::from(count) - 2])?.strip_prefix('v')?;
    Arrangement::ALL.into_iter().find(|lanes| lanes.suffix() == rest).map(|lanes| Form { load, count, lanes })
}

/// `llvm.aarch64.neon.st3.v16i8.p0`: the hook's intrinsic, its id naming the
/// direction and the count.
pub fn intrinsic(name: &str) -> Option<TargetIntrinsic> {
    let rest = name.strip_prefix("llvm.aarch64.neon.")?;
    let (kind, _) = rest.split_once('.')?;
    let (load, digit) = match (kind.strip_prefix("ld"), kind.strip_prefix("st")) {
        (Some(digit), _) => (true, digit),
        (_, Some(digit)) => (false, digit),
        _ => return None,
    };
    let count = match digit {
        "2" => 2,
        "3" => 3,
        "4" => 4,
        _ => return None,
    };
    Some(TargetIntrinsic { id: BASE + (u32::from(load) << 4) + count, chained: true })
}

fn arrangement_of(vt: llrm_dagisel::matcher::Vt) -> Option<Arrangement> {
    Some(match vt {
        mvt::v16i8 => Arrangement::B16,
        mvt::v8i16 | mvt::v8f16 | mvt::v8bf16 => Arrangement::H8,
        mvt::v4i32 | mvt::v4f32 => Arrangement::S4,
        mvt::v2i64 | mvt::v2f64 => Arrangement::D2,
        mvt::v8i8 => Arrangement::B8,
        mvt::v4i16 => Arrangement::H4,
        mvt::v2i32 | mvt::v2f32 => Arrangement::S2,
        _ => return None,
    })
}

/// The machine opcode named `name`.
fn opcode_of(name: &str) -> Option<u16> {
    static IDS: std::sync::LazyLock<HashMap<&'static str, u16>> = std::sync::LazyLock::new(|| {
        llrm_dagisel::generated::aarch64::aarch64_apple_m1::MACHINE_OPCODES
            .iter()
            .filter(|(_, name)| form_of(name).is_some())
            .map(|&(id, name)| (name, id as u16))
            .collect()
    });
    IDS.get(name).copied()
}

/// `SelectLoad`: `INTRINSIC_W_CHAIN` of an `ldN` is `LDNxv..` over the address
/// and the chain, its `N` vectors and the chain the node's results.
fn select_load(
    dag: &mut impl AddrDag,
    node: u32,
) -> Option<Outcome> {
    let id = u32::try_from(dag.constant(dag.operand(node, 1))?).ok()?.checked_sub(BASE)?;
    let (load, count) = (id >> 4 != 0, (id & 15) as usize);
    if !load || !(2..=4).contains(&count) {
        return None;
    }
    let vt = dag.value_type(PinValue::new(node, 0));
    let lanes = arrangement_of(vt)?;
    let name = format!("LD{count}{}v{}", COUNTS[count - 2], lanes.suffix());
    let opcode = opcode_of(&name)?;
    let (chain, address) = (dag.operand(node, 0), dag.operand(node, 2));
    let mut vts = vec![vt; count];
    vts.push(mvt::Other);
    let load = dag.machine_node(opcode, &vts, &[address, chain]);
    dag.replace_node(node, load);
    Some(Outcome::Selected)
}

/// `SelectStore`: `INTRINSIC_VOID` of a `stN` is `STNxv..` over the `N`
/// vectors, the address and the chain. `None` for any other node.
pub fn select(
    dag: &mut impl AddrDag,
    node: u32,
) -> Option<Outcome> {
    if dag.opcode(node) == isd::INTRINSIC_W_CHAIN {
        return select_load(dag, node);
    }
    if dag.opcode(node) != isd::INTRINSIC_VOID {
        return None;
    }
    let id = u32::try_from(dag.constant(dag.operand(node, 1))?).ok()?.checked_sub(BASE)?;
    let (load, count) = (id >> 4 != 0, (id & 15) as usize);
    if load || !(2..=4).contains(&count) {
        return None;
    }
    let vectors: Vec<PinValue> = (0..count).map(|at| dag.operand(node, 2 + at)).collect();
    let lanes = arrangement_of(dag.value_type(vectors[0]))?;
    let name = format!("ST{count}{}v{}", COUNTS[count - 2], lanes.suffix());
    let opcode = opcode_of(&name)?;
    let (chain, address) = (dag.operand(node, 0), dag.operand(node, 2 + count));
    let mut operands = vectors;
    operands.extend([address, chain]);
    let store = dag.machine_node(opcode, &[mvt::Other], &operands);
    dag.replace_node(node, store);
    Some(Outcome::Selected)
}
