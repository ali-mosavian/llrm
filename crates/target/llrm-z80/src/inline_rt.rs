//! A runtime routine used once in a module is placed at its call site: the
//! `call` and the routine's `ret` (or the tail `jp`) go, as the inliner drops
//! the call to the last user of a static function. Only leaf routines qualify:
//! no stack, no calls, jumps to their own local labels, one `ret` at the end.
//! It is placed before the jumps are relaxed (`compile::module_text`), so the
//! one relaxation sees its bytes.

use crate::expand::Line;

/// Expands each leaf routine of `runtime` that one line of `functions` alone
/// names where that line calls it. A routine the module defines itself is not
/// the runtime's.
pub fn place_sole_uses(
    functions: &mut [&mut Vec<Line>],
    defined: &[String],
    runtime: &str,
) {
    for (name, body) in leaf_routines(runtime) {
        if defined.contains(&name) {
            continue;
        }
        let mut mentions = functions.iter().enumerate().flat_map(|(function, lines)| {
            lines.iter().enumerate().filter(|(_, line)| mentions(line, &name)).map(move |(at, _)| (function, at))
        });
        let (Some((function, at)), None) = (mentions.next(), mentions.next()) else { continue };
        drop(mentions);
        let Line::Inst(site) = &functions[function][at] else { continue };
        let tail = match site.split_once(' ') {
            Some(("call", target)) if target == name => false,
            Some(("jp", target)) if target == name => true,
            _ => continue,
        };
        functions[function].splice(at..=at, expand(&name, &body, tail));
    }
}

/// Whether `line` names `symbol`, as a whole word.
fn mentions(
    line: &Line,
    symbol: &str,
) -> bool {
    let Line::Inst(text) = line else { return false };
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let code = text.split(';').next().unwrap_or("");
    code.match_indices(symbol)
        .any(|(at, _)| !code[..at].ends_with(word) && !code[at + symbol.len()..].starts_with(word))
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
) -> Vec<Line> {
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
    let mut out = Vec::new();
    for (number, line) in body.iter().enumerate() {
        let line = rename(line);
        let (label, inst) = match line.split_once(':') {
            Some((label, rest)) if !label.contains(char::is_whitespace) => (Some(label), rest.trim()),
            _ => (None, line.trim()),
        };
        out.extend(label.map(|label| Line::Label(label.to_owned())));
        if !inst.is_empty() && (tail || number != last) {
            out.push(Line::Inst(as_printed(inst)));
        }
    }
    out
}

/// `ld\tb,h` as the printer writes it, `ld b, h`: the byte table reads that.
fn as_printed(inst: &str) -> String {
    match inst.split_once(char::is_whitespace) {
        Some((op, operands)) => {
            format!("{op} {}", operands.split(',').map(str::trim).collect::<Vec<_>>().join(", "))
        }
        None => inst.to_owned(),
    }
}
