//! A runtime routine used once in a module is placed at its call site: the
//! `call` and the routine's `ret` (or the tail `jp`) go, as the inliner drops
//! the call to the last user of a static function. Only leaf routines qualify:
//! no stack, no calls, jumps to their own local labels, one `ret` at the end.
//! The functions' jumps are relaxed by then, so one a routine pushed out of
//! reach is made long again.

use std::collections::HashMap;

use crate::expand::{REACH, SHORT, text_bytes};

/// The module's assembly with each sole-use leaf routine of `runtime` expanded
/// where it is called.
pub fn inline_sole_uses(
    module: &str,
    runtime: &str,
) -> String {
    let mut text = module.to_owned();
    for (name, body) in leaf_routines(runtime) {
        let mentions = mentions(&text, &name);
        let [site] = mentions.as_slice() else { continue };
        let line = text.lines().nth(*site).expect("a mention is a line");
        let tail = match line.trim() {
            call if call == format!("call {name}") => false,
            jump if jump == format!("jp {name}") => true,
            _ => continue,
        };
        let expanded = expand(&name, &body, tail);
        text = text
            .lines()
            .enumerate()
            .fold(
                String::new(),
                |mut out, (number, line)| {
                    if number == *site {
                        out.push_str(&expanded)
                    } else {
                        out.push_str(line);
                        out.push('\n')
                    }
                    out
                },
            );
    }
    if text == module { text } else { lengthened(text) }
}

/// The target of the relative jump `inst`, and the absolute form of it: `djnz`
/// is the `dec b` and `jp nz` it was made of.
fn absolute(inst: &str) -> Option<(&str, String)> {
    let (op, args) = inst.split_once(char::is_whitespace)?;
    let target = args.rsplit(',').next()?.trim();
    match op {
        "jr" => Some((target, format!("\tjp {}\n", args.trim()))),
        "djnz" => Some((target, format!("\tdec b\n\tjp nz, {target}\n"))),
        _ => None,
    }
}

/// `text` with each relative jump that does not reach its target in the
/// absolute form. A longer jump may push another out of reach: the layout is
/// judged until none is.
fn lengthened(mut text: String) -> String {
    while let Some(longer) = lengthened_once(&text) {
        text = longer;
    }
    text
}

fn lengthened_once(text: &str) -> Option<String> {
    // a local label (`5$`) is known between two others only
    let (mut at, mut scope) = (0, 0);
    let mut labels: HashMap<(usize, &str), i64> = HashMap::new();
    let mut jumps = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if let Some(label) = line.strip_suffix(':').filter(|_| !line.starts_with(char::is_whitespace)) {
            let label = label.trim_end_matches(':');
            if !label.ends_with('$') {
                scope += 1;
            }
            labels.insert((if label.ends_with('$') { scope } else { 0 }, label), at);
            continue;
        }
        let inst = line.trim();
        if let Some((target, long)) = absolute(inst) {
            at += SHORT;
            jumps.push((number, at, if target.ends_with('$') { scope } else { 0 }, target, long));
        } else {
            at += code_bytes(inst);
        }
    }
    let far: HashMap<usize, String> = jumps
        .into_iter()
        .filter(|(_, end, scope, target, _)| {
            labels.get(&(*scope, *target)).is_some_and(|to| !REACH.contains(&(to - end)))
        })
        .map(|(number, .., long)| (number, long))
        .collect();
    if far.is_empty() {
        return None;
    }
    let lines = text.lines().enumerate();
    Some(lines.map(|(number, line)| far.get(&number).cloned().unwrap_or_else(|| format!("{line}\n"))).collect())
}

/// The bytes of a line of the module that is no label: a directive or an
/// assignment (`-g`) has none but a table's word.
fn code_bytes(inst: &str) -> i64 {
    match inst.strip_prefix('.') {
        Some(directive) => i64::from(directive.starts_with("dw")) * 2,
        None if inst.is_empty() || inst.contains('=') => 0,
        None => i64::from(text_bytes(&inst.replace('\t', " "))),
    }
}

/// The numbers of the lines that name `symbol`, as a whole word.
fn mentions(
    text: &str,
    symbol: &str,
) -> Vec<usize> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            let code = line.split(';').next().unwrap_or("");
            code.match_indices(symbol)
                .any(|(at, _)| !code[..at].ends_with(word) && !code[at + symbol.len()..].starts_with(word))
        })
        .map(|(number, _)| number)
        .collect()
}

/// `(label, lines)` of the runtime's routines that can be placed inline.
fn leaf_routines(runtime: &str) -> Vec<(String, Vec<String>)> {
    let mut routines: Vec<(String, Vec<String>)> = Vec::new();
    for line in runtime.lines() {
        let code = line.split(';').next().unwrap_or("").trim_end();
        if code.trim().is_empty() || code.trim_start().starts_with('.') {
            continue;
        }
        let global = code.split_once(':').filter(|(label, _)| {
            !code.starts_with(char::is_whitespace) && !label.ends_with('$') && !label.contains(char::is_whitespace)
        });
        match global {
            Some((label, rest)) => {
                routines.push((label.to_owned(), Vec::new()));
                if !rest.trim().is_empty() {
                    routines.last_mut().expect("just pushed").1.push(rest.to_owned());
                }
            }
            None => {
                if let Some((_, body)) = routines.last_mut() {
                    body.push(code.to_owned());
                }
            }
        }
    }
    routines.retain(|(_, body)| is_leaf(body));
    routines
}

/// The instruction on a body line, after any label.
fn instruction(line: &str) -> &str {
    match line.split_once(':') {
        Some((label, rest)) if !label.contains(char::is_whitespace) => rest.trim(),
        _ => line.trim(),
    }
}

fn is_leaf(body: &[String]) -> bool {
    let insts: Vec<&str> = body.iter().map(|line| instruction(line)).filter(|inst| !inst.is_empty()).collect();
    let local = |target: &str| target.trim().strip_suffix('$').is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()));
    insts.last() == Some(&"ret")
        && insts.iter().filter(|inst| inst.starts_with("ret")).count() == 1
        && insts.iter().all(|inst| {
            let (op, args) = inst.split_once(char::is_whitespace).unwrap_or((inst, ""));
            match op {
                "ret" => true,
                "call" | "push" | "pop" | "rst" | "reti" | "retn" => false,
                "jp" | "jr" | "djnz" => local(args.rsplit(',').next().unwrap_or("")),
                _ => !args.split(',').any(|arg| matches!(arg.trim(), "sp" | "ix") || arg.contains("(ix")),
            }
        })
}

/// The routine's lines with local labels made unique to `name`; a call drops
/// the final `ret`.
fn expand(
    name: &str,
    body: &[String],
    tail: bool,
) -> String {
    let rename = |line: &str| {
        let mut out = String::new();
        let mut rest = line;
        while let Some(at) = rest.find('$') {
            let digits = rest[..at].chars().rev().take_while(char::is_ascii_digit).count();
            out.push_str(&rest[..at - digits]);
            out.push_str(&format!("{name}_{}", &rest[at - digits..at]));
            rest = &rest[at + 1..];
        }
        out.push_str(rest);
        out
    };
    let last = body.iter().rposition(|line| instruction(line) == "ret").expect("a leaf routine ends in ret");
    let mut out = String::new();
    for (number, line) in body.iter().enumerate() {
        let line = rename(line);
        let (label, inst) = match line.split_once(':') {
            Some((label, rest)) if !label.contains(char::is_whitespace) => (Some(label), rest.trim()),
            _ => (None, line.trim()),
        };
        if let Some(label) = label {
            out.push_str(&format!("{label}:\n"));
        }
        if !inst.is_empty() && !(number == last && !tail) {
            out.push_str(&format!("\t{inst}\n"));
        }
    }
    out
}
