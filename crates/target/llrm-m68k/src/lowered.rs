//! m68k's use of the shared memo of lowered functions
//! (`llrm_codegen::backend::reuse`): a module trial lowers the differing
//! functions of two builds of the module, and the base side of each trial is
//! the same lowering again. A function is taken from an earlier lowering of
//! the compile where its IR, the module around it and the build's options are
//! unchanged and the one fact it reads of another function still holds:
//! [`crate::routine::mulsi3_share`].

use std::cell::RefCell;

use llrm_codegen::backend::reuse::{self, Key};
use llrm_mir::Module;

use crate::compile::{Item, Options};
use crate::dagisel::hooks::Cpu;
use crate::timing::Price;

/// What a lowering read of the other functions of its module: the bytes of
/// `__mulsi3` it was charged under `price`.
#[derive(Clone)]
pub struct Read {
    price: Price,
    share: usize,
}

/// The lowerings of one compile.
pub type Memo = reuse::Memo<Vec<Item>, Read>;

thread_local! {
    static READS: RefCell<Vec<Read>> = const { RefCell::new(Vec::new()) };
}

/// A build was charged `share` bytes of `__mulsi3` under `price`.
pub fn read_mulsi3_share(
    price: Price,
    share: usize,
) {
    READS.with(|reads| reads.borrow_mut().push(Read { price, share }));
}

/// `run` and the reads it made.
fn reading<T>(run: impl FnOnce() -> T) -> (T, Vec<Read>) {
    let outer = READS.with(|reads| reads.take());
    let made = run();
    let own = READS.with(|reads| std::mem::replace(&mut *reads.borrow_mut(), outer));
    (made, own)
}

/// The functions `names` of `module`, each taken from `memo` or lowered by
/// `lower`.
pub fn functions(
    memo: &Memo,
    module: &Module,
    names: &[String],
    cpu: Cpu,
    options: Options,
    lower: impl Fn(&str) -> Result<Vec<Item>, String>,
) -> Result<Vec<(String, Vec<Item>)>, String> {
    let texts: llrm_support::hash::HashMap<String, String> = llrm_mir::print::functions(module).into_iter().collect();
    let surroundings: std::rc::Rc<str> = llrm_mir::print::surroundings(module).into();
    let settings = format!("{options:?} {cpu:?}");
    names
        .iter()
        .map(|name| {
            let text = reuse::text(name, &texts).ok_or_else(|| format!("@{name}: not printed"))?;
            // the function's labels are numbered by its place in the module
            let number = module.named(name).map_or(0, |id| crate::compile::function_number(module, id));
            let key = Key { text, surroundings: surroundings.clone(), settings: format!("{settings} number {number}") };
            let got = memo.lowered(
                name,
                key,
                |read| crate::routine::mulsi3_share(module, name, cpu, read.price) == read.share,
                |one, other| format!("{one:?}") == format!("{other:?}"),
                || {
                    let (items, reads) = reading(|| lower(name));
                    Ok((items?, reads))
                },
            )?;
            Ok((name.clone(), got.made))
        })
        .collect()
}
