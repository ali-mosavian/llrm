//! The runtime a module is compiled against, stated in the module: what the
//! back end needs to call it, and what no attribute of a function says.
//!
//! `!llrm.runtime` has a node for each fact, its name first: `family`,
//! `hosted`, `preserved` and `stack`. It is no module flag: a module of
//! `llvm.module.flags` without "PIC Level" is one clang compiled as static
//! code (`Module::position_independent`).
//!
//! # Example
//! ```text
//! !llrm.runtime = !{!0, !1}
//! !0 = !{!"family", !"nib"}
//! !1 = !{!"preserved", !"si", !"di"}
//! ```

use llrm_mir::{ConstantKind, MetadataId, MetadataNode, MetadataOperand, Module};

use crate::model::{Program, RuntimeProfile, StackCheck};

const RUNTIME: &str = "llrm.runtime";

/// How a module calls its runtime.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Family {
    pub runtime: RuntimeProfile,
    /// The runtime is a host's (`RuntimePromises::hosted`).
    pub hosted: bool,
    /// The registers a call no runtime contract describes keeps.
    pub preserved: Vec<String>,
    /// The runtime's stack limit and overflow handler, where the program
    /// checks its stack.
    pub stack_check: Option<StackCheck>,
}

impl Family {
    pub fn of(program: &Program) -> Self {
        Self {
            runtime: program.runtime,
            hosted: program.promises.hosted,
            preserved: program.preserved.clone(),
            stack_check: program.stack_check.clone(),
        }
    }

    /// `module` stating it.
    pub fn state(
        &self,
        module: &mut Module,
    ) {
        let text = |one: &str| MetadataOperand::String(one.to_owned());
        let mut facts = vec![vec![text("family"), text(self.runtime.value())]];
        if self.hosted {
            facts.push(vec![text("hosted")]);
        }
        if !self.preserved.is_empty() {
            facts.push(
                std::iter::once("preserved").chain(self.preserved.iter().map(String::as_str)).map(text).collect(),
            );
        }
        if let Some(StackCheck { limit, handler, far, red_zone, entry }) = &self.stack_check {
            let wide = module.context.types.int(64);
            let red_zone = module.context.int(wide, i128::from(*red_zone));
            let distance = if *far { "far" } else { "near" };
            let mut fact = vec![text("stack"), text(limit), text(handler), text(distance)];
            fact.push(MetadataOperand::Constant(red_zone));
            fact.extend(entry.as_deref().map(text));
            facts.push(fact);
        }
        let nodes = facts
            .into_iter()
            .map(|operands| {
                module.metadata.push(MetadataNode { distinct: false, operands });
                MetadataId(module.metadata.len() as u32 - 1)
            })
            .collect();
        module.named_metadata.push((RUNTIME.to_owned(), nodes));
    }

    /// What `module` states.
    pub fn stated(module: &Module) -> Result<Self, String> {
        let nodes = module.named_metadata.iter().filter(|(name, _)| name == RUNTIME).flat_map(|(_, nodes)| nodes);
        let facts: Vec<&[MetadataOperand]> =
            nodes.map(|node| module.metadata[node.0 as usize].operands.as_slice()).collect();
        let fact = |name: &str| {
            facts
                .iter()
                .find_map(
                    |one| match one.split_first() {
                        Some((MetadataOperand::String(first), rest)) if first == name => Some(rest),
                        _ => None,
                    },
                )
        };
        let text = |one: &MetadataOperand| match one {
            MetadataOperand::String(text) => Ok(text.clone()),
            other => Err(format!("!{RUNTIME}: {other:?} is no text")),
        };
        let runtime = match fact("family") {
            Some([MetadataOperand::String(name)]) => RuntimeProfile::from_value(name),
            _ => None,
        };
        let stack_check = match fact("stack") {
            None => None,
            Some([limit, handler, distance, MetadataOperand::Constant(red_zone), entry @ ..]) => {
                let ConstantKind::Int(red_zone) = module.context.get(*red_zone).kind else {
                    return Err(format!("!{RUNTIME}: a red zone that is no number"));
                };
                Some(StackCheck {
                    limit: text(limit)?,
                    handler: text(handler)?,
                    far: text(distance)? == "far",
                    red_zone: red_zone as i64,
                    entry: entry.first().map(text).transpose()?,
                })
            }
            Some(_) => return Err(format!("!{RUNTIME}: a stack check without its limit, handler or red zone")),
        };
        Ok(Self {
            runtime: runtime.ok_or_else(|| format!("the module states no runtime in !{RUNTIME}"))?,
            hosted: fact("hosted").is_some(),
            preserved: fact("preserved").unwrap_or_default().iter().map(text).collect::<Result<_, _>>()?,
            stack_check,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A saved module that lost one compiled its calls for another runtime.
    #[test]
    fn a_saved_module_states_the_runtime_it_was_given() {
        let plain =
            Family { runtime: RuntimeProfile::Freestanding, hosted: false, preserved: Vec::new(), stack_check: None };
        let check = |entry: Option<&str>| StackCheck {
            limit: "limit".to_owned(),
            handler: "over\"flow".to_owned(),
            far: entry.is_some(),
            red_zone: 512,
            entry: entry.map(str::to_owned),
        };
        let kept = || vec!["si".to_owned(), "di".to_owned()];
        for family in [
            plain.clone(),
            Family { hosted: true, preserved: kept(), stack_check: Some(check(None)), ..plain.clone() },
            Family { runtime: RuntimeProfile::Qb45, stack_check: Some(check(Some("enter"))), ..plain },
        ] {
            let mut module = Module::default();
            family.state(&mut module);
            let saved = llrm_mir::parse::module(&llrm_mir::print::module(&module)).expect("reads back");
            assert_eq!(Family::stated(&saved), Ok(family));
        }
        assert!(Family::stated(&Module::default()).is_err());
    }
}
