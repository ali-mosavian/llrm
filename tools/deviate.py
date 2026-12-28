#!/usr/bin/env python3
"""The one reader of `DEVIATE` comments: a deviation from the pin is recorded in the comment, and the comment names who removes it and when.

    DEVIATE <id> <owner> <exit>                 e.g. `// DEVIATE DIV-HOT m68k 2026-12-15`
    DEVIATE <id> (owner <name>, exit <date>)    the older spelling, read the same (other fields may stand in the parenthesis, or `, owner ...` after the id)

A declaration without an exit there still has `no exit`, but it expires by the newest `exit DATE` or `review DATE` its own text names (`DEVIATE D11: ... Owner w-6, exit 2026-11-30.`).

A marker that names an owner or an exit but no id (`DEVIATE (owner x, exit d)`) is a problem, `no id`: the scan cannot date it. It is known as `NOID:<file>:<owner>:<exit>`.
`DEVIATE <id>:` and `DEVIATE <id> (...)` without both fields are declarations the scan cannot read: --list prints them `unparsed` with their text. Any other
`DEVIATE <id>` (followed by a word, `,`, `.` or `)`) only mentions a deviation declared elsewhere. An owner is one word; `owners the three x86 sessions` names none.
A session name maps to its role through the `session = role` lines of tools/deviate_owners.txt.

`exit` is a date, `YYYY-MM-DD`, optionally followed by the condition that ends it. A deviation that costs a judged cell also says `cost +12 B Os m32` (or `clk`,
`Ir`); one with a cost and no row in docs/working/*rows*.md (first column) is a refusal. Neutral or structural deviations carry no cost and stay comments.

    tools/deviate.py [--list] [--today YYYY-MM-DD]     prints every id with its owner, exit and cost; exit 1 for a problem not in tools/deviate_baseline.txt

A problem is: no owner, an owner not in tools/deviate_owners.txt, no exit, an exit more than GRACE_DAYS in the past (inside the grace it is a WARN line for the owner), a cost without a row, a clash. tools/deviate_baseline.txt lists the ids that had a problem
when the scan landed; it only shrinks (a baselined id that is clean, or that no marker declares, must leave it), and a new id with a problem fails. The baseline never covers an
owner not in the registry. A line `ID until YYYY-MM-DD` covers the id through that day: a WARN before, a refusal after; `owner NAME` after it names who is told. A bumped date with nothing re-measured is refused in review.
"""

from __future__ import annotations

import datetime
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

TABLE_ID = "TABLE:"  # the id of a module-doc table row that names an owner or an exit: `TABLE:<file>:<row>`
NO_ID = "NOID:"  # the id a marker without one is known by: `NOID:<file>:<owner>:<exit>`, `~2` for the second of the same
ROOT = Path(__file__).resolve().parent.parent
GRACE_DAYS = 7  # an exit that passed this recently warns its owner; a refusal needs a week of notice, so a stale date in someone else's comment cannot stop every landing overnight
BASELINE = ROOT / "tools/deviate_baseline.txt"
OWNERS = ROOT / "tools/deviate_owners.txt"  # targets and roles, not sessions
SCAN = ("crates", "tools", "machine", "docs/working")  # every tracked file there: an extension list left `.times`, `.regs` and `.isel` unread
SKIP_TEXT = ("_tests.rs", "/tests/", "/test_", "deviate.py", "deviate_baseline.txt", "-rows.md", "_rows.md", "rows.md")
NAME = r"[A-Za-z0-9][A-Za-z0-9_-]*"
DATE = r"\d{4}-\d\d-\d\d"
ID = r"(?=[A-Za-z0-9-]*[0-9-])[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*"  # segments joined by hyphens, any case, a digit or a hyphen in it: `6502-COMMUTE`, `3b-1`, `z80-lsr-drop`; `DEVIATE FROM` is prose
BARE = rf"[A-Z]{{2,}}(?=\s*[(,;]\s*(?:owner|exit)\b|\s+{NAME}\s+{DATE}\b)"  # `THROUGHPUT (owner m64, exit ...)`: a word alone is an id only where its own declaration names both
HEAD = re.compile(rf"(?<!numbered )\bDEVIATE\s+(?P<id>{ID}|{BARE})\b")
STRICT = re.compile(rf"^\s+(?P<owner>{NAME})\s+(?P<exit>{DATE})\b")
OPENER = re.compile(r"\s*(?:(?P<paren>\()|(?P<comma>[,;])(?=\s*(?:owner|exit)\b)|(?P<colon>:|,[^,.;:()]{1,60}:))")  # `DEVIATE 12, no `ptrtoaddr`:` titles its declaration
MORE = re.compile(rf"\s*(?:,|/|\band\b)\s*(?P<id>{ID})\b(?!-)")  # `DEVIATE LG1, LG2:` and `DEVIATE A / B:` declare both
OWNER = re.compile(rf"owners?[ :]+`?(?P<name>{NAME})`?")
EXIT = re.compile(rf"exit[ :]+(?P<date>{DATE})\b")
EXIT_TEXT = re.compile(r"exit\b[ :]")  # an exit field with words after it, its date a later field
PROSE_EXIT = re.compile(rf"\b(?P<word>exit|review)\b(?:(?!\b(?:exit|review)\b)[^.;()|]){{0,60}}?(?P<date>{DATE})\b", re.I)  # `DEVIATE D11: ... Owner w-6, exit 2026-11-30.`, `Exit: with X, 2026-11-30`
COST = re.compile(r"\bcost\s+(?P<cost>[+-]\d+(?:\.\d+)?\s*(?:B|clk|Ir)\b[^;.)]*)")
IDLESS = re.compile(r"\bDEVIATE\s*(?=\()|\bDEVIATE\s+(?=(?:owner|exit)\b)")  # a marker that names an owner or an exit but no id before it
IDLESS_TEXT = 200  # how far past the word its owner or exit clause is looked for
TABLE_HEAD = re.compile(r"^\s*//[/!]\s*\|\s*#\s*\|\s*DEVIATE\s*\|\s*$")
TABLE_ROW = re.compile(r"^\s*//[/!]\s*\|\s*(?P<row>[^|\s-][^|]*?)\s*\|(?P<text>.*)\|\s*$")
TABLE_OWNER = re.compile(rf"\bowners?[ :]+`?(?P<name>{NAME})`?(?=\s*[;.,|)]|\s*$)", re.I)  # `Owner mir-undef;`, not prose such as `names no owner and no exit`
TABLE_EXIT = re.compile(rf"\bexit[ :]+(?P<date>{DATE})\b", re.I)
COMMENT = re.compile(r"^\s*(?://[/!]?|#|\*|/\*+|--)\s?(?P<text>.*)$")


@dataclass
class Deviation:
    id: str
    where: str
    owner: str = ""
    exit: str = ""
    cost: str = ""
    clash: str = ""  # where the same id is declared with another owner or exit: ids are unique across the tree
    sites: list[str] = field(default_factory=list)  # every declaration of a clashing id, `file:line (owner O, exit E)`: the record names only one
    raw: str = ""  # the declaration's text when it names no owner or no exit
    prose: tuple[str, str, str] = ("", "", "")  # (date, `exit` or `review`, where): the newest in the text of a declaration whose fields name no exit. No field the scan accepts, but it expires all the same

    def warning(self, today: datetime.date, owners: set[str], baselined: bool = False, until: str = "", holder: str = "") -> str:
        """The notice for an exit that passed inside the grace, or for a baselined id before its `until`; empty otherwise (or when the owner is wrong: that is a problem, not a notice).
        `holder` is who its baseline line names: it is told whoever the comment names.
        A baselined id with no `until` is refused a week after its exit like any other: the baseline hid FO-1 and the wasm exits."""
        owner = holder or self.owner
        if not holder and owner not in owners:
            return ""
        if baselined and until:
            after = datetime.date.fromisoformat(until) + datetime.timedelta(days=1)
            return f"{self.id} | {self.where} | owner {owner}: baselined until {until}; refused from {after}" if today < after else ""
        for due, word in ((self.exit, "exit"), self.prose[:2]):
            late = (today - datetime.date.fromisoformat(due)).days if due else 0
            if 0 < late <= GRACE_DAYS:
                after = datetime.date.fromisoformat(due) + datetime.timedelta(days=GRACE_DAYS + 1)
                return f"{self.id} | {self.where} | owner {owner}: {word} {due} passed {late} days ago; refused from {after}"
        return ""

    def problems(self, today: datetime.date, owners: set[str], rows: set[str]) -> list[str]:
        found = ["a numeric id is not unique across the tree: name it"] if self.id.isdigit() else []
        if self.id.startswith(TABLE_ID):
            return ["table-form DEVIATE row: the scan reads markers, so its exit is never enforced: write `DEVIATE <ID> (owner .., exit ..)` and give it a row"]
        if self.id.startswith(NO_ID):
            return ["no id: the marker names an owner or an exit but no id, so the scan cannot date it: write `DEVIATE <ID> (owner .., exit ..)` and give it a row"]
        if not self.owner:
            found.append("no owner")
        elif self.owner not in owners:
            found.append(f"owner {self.owner} is not a target or role in tools/deviate_owners.txt")
        if not self.exit:
            found.append("no exit")
        elif datetime.date.fromisoformat(self.exit) + datetime.timedelta(days=GRACE_DAYS) < today:
            found.append(f"exit {self.exit} has passed")
        due, word, where = self.prose
        if due and datetime.date.fromisoformat(due) + datetime.timedelta(days=GRACE_DAYS) < today:
            found.append(f"{word} {due} in the text at {where} has passed")
        if self.cost and self.id not in rows:
            found.append("a measured cost with no row")
        if self.clash:
            found.append(f"the id is also declared at {self.clash} with another owner or exit: rename one" + (f" ({'; '.join(self.sites)})" if self.sites else ""))
        return found


def blocks(text: str):
    """(first line number, joined comment text) of each run of comment lines."""
    start, run = 0, []
    for number, line in enumerate([*text.splitlines(), ""], 1):
        found = COMMENT.match(line)
        if found:
            start = start or number
            run.append(found["text"])
            continue
        if run:
            yield start, " ".join(run)
        start, run = 0, []


def fields(text: str, comma: bool) -> list[str]:
    """The comma- or semicolon-separated fields of a marker's parenthesis (or, after `DEVIATE X,`, of its clause), nested parentheses kept whole."""
    out, depth, start = [], 0, 0
    for at, char in enumerate(text):
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth < 0:
                break
        elif depth == 0 and char in ",;":
            out.append(text[start:at].strip())
            start = at + 1
        elif comma and depth == 0 and text.startswith(". ", at):
            break
    else:
        at = len(text)
    return [*out, text[start:at].strip()]


def parse(body: str) -> tuple[bool, str, str]:
    """(declares, owner, exit) of the text after `DEVIATE <id>`: the one reader of both marker grammars. Not a declaration: a mention."""
    if strict := STRICT.match(body):
        return True, strict["owner"], strict["exit"]
    opener = OPENER.match(body)
    if not opener:
        return False, "", ""
    if opener["colon"]:
        return True, "", ""
    parts = fields(body[opener.end() :], bool(opener["comma"]))
    owner = next((found["name"] for part in parts if (found := OWNER.fullmatch(part))), "")
    exit_ = next((found["date"] for part in parts if (found := EXIT.match(part))), "")
    if not exit_:  # `(exit: <what ends it>, owner x, DATE)`: the first bare date after the exit field; a `review DATE` is not one
        at = next((at for at, part in enumerate(parts) if EXIT_TEXT.match(part)), None)
        exit_ = next((part for part in parts[at + 1 :] if re.fullmatch(DATE, part)), "") if at is not None else ""
    return True, owner, exit_


def read(text: str, where: str) -> list[Deviation]:
    """The deviations declared in `text`. One block can declare several ids: each takes the owner, exit and cost that follow it up to the next id."""
    out = []
    for number, block in blocks(text):
        marks = list(HEAD.finditer(block))
        for at, mark in enumerate(marks):
            end = marks[at + 1].start() if at + 1 < len(marks) else len(block)
            body = block[mark.end() : end]
            ids, rest = [mark["id"]], body
            while more := MORE.match(rest):
                ids.append(more["id"])
                rest = rest[more.end() :]
            declares, owner, exit_ = parse(rest)
            declares = declares or (mark["id"].isdigit() and rest.lstrip().startswith(","))  # a module's numbered list: `DEVIATE 21, \`canBeFreed\` is ...`
            if not declares:
                continue
            cost = COST.search(body)
            raw = "" if owner and exit_ else (mark[0] + body)[:120].strip()
            due, word = ("", "") if exit_ else max(((found["date"], found["word"].lower()) for found in PROSE_EXIT.finditer(rest)), default=("", ""))
            out += [Deviation(ident, f"{where}:{number}", owner, exit_, cost["cost"].strip() if cost else "", raw=raw, prose=(due, word, f"{where}:{number}")) for ident in ids]
    seen: dict[str, int] = {}
    for number, block in blocks(text):
        for mark in IDLESS.finditer(block):
            clause = block[mark.end() : mark.end() + IDLESS_TEXT]
            if clause.startswith("("):  # its own parenthesis only: prose after it may say `early exit`
                clause = clause[: next((at for at, char in enumerate(clause) if char == ")"), len(clause))]
            owner, exit_ = OWNER.search(clause), EXIT.search(clause)
            if not (owner or exit_ or re.match(r"\s*exit\b", clause)):
                continue
            key = f"{NO_ID}{where}:{owner['name'] if owner else '-'}:{exit_['date'] if exit_ else '-'}"
            seen[key] = seen.get(key, 0) + 1
            ident = key if seen[key] == 1 else f"{key}~{seen[key]}"
            out.append(Deviation(ident, f"{where}:{number}", owner["name"] if owner else "", exit_["date"] if exit_ else "", raw=(mark[0] + clause)[:120].strip()))
    return out + table_rows(text, where)


def table_rows(text: str, where: str) -> list[Deviation]:
    """Every row of a module doc's `| # | DEVIATE |` table: a declaration the marker grammar never read (ree.rs D1 lapsed 2026-11-30 unseen), with the owner and exit it names, if any."""
    out, inside = [], False
    for number, line in enumerate(text.splitlines(), 1):
        if TABLE_HEAD.match(line):
            inside = True
            continue
        row = TABLE_ROW.match(line) if inside else None
        if not row:
            inside = inside and bool(re.match(r"^\s*//[/!]\s*\|", line))
            continue
        owner, exit_ = TABLE_OWNER.search(row["text"]), TABLE_EXIT.search(row["text"])
        out.append(Deviation(f"{TABLE_ID}{where.split(':')[0]}:{row['row']}", f"{where}:{number}", owner["name"] if owner else "", exit_["date"] if exit_ else "", raw=row["text"][:120].strip()))
    return out


def files() -> list[str]:
    listed = subprocess.run(["git", "ls-files", "-z", "--", *SCAN], cwd=ROOT, capture_output=True, text=True, check=True).stdout.split("\0")
    return [one for one in listed if one and not one.endswith(".patch") and not any(skip in one for skip in SKIP_TEXT)]  # a patch is no code in force


def declarations(paths: list[str] | None = None) -> dict[str, Deviation]:
    """One record per id: the first declaration that names an owner and an exit, else the first with either, else the first mention (a reference elsewhere, `see DEVIATE SD13`,
    is no record). A cost stated in any declaration of the id belongs to the record."""
    best: dict[str, Deviation] = {}
    cost: dict[str, str] = {}
    declared: dict[str, list[Deviation]] = {}
    prose: dict[str, tuple[str, str, str]] = {}  # the first to pass of an id's declarations
    for path in paths if paths is not None else files():
        try:
            text = (ROOT / path).read_text(errors="replace")
        except OSError:
            continue
        for one in read(text, path):
            if one.cost:
                cost.setdefault(one.id, one.cost)
            if one.prose[0]:
                prose[one.id] = min(prose.get(one.id, one.prose), one.prose)
            if one.owner or one.exit:
                declared.setdefault(one.id, []).append(one)
            have = best.get(one.id)
            if have is None or (bool(one.owner) + bool(one.exit)) > (bool(have.owner) + bool(have.exit)):
                best[one.id] = one
    for ident, text in cost.items():
        best[ident].cost = text
    for ident, due in prose.items():
        best[ident].prose = due
    roles = aliases()
    for one in best.values():
        one.owner = roles.get(one.owner, one.owner)
    for sites in declared.values():
        for one in sites:
            one.owner = roles.get(one.owner, one.owner)
    for ident, sites in declared.items():
        chosen = best[ident]
        for one in sites:  # a field one site lacks is read from another site of the same id
            chosen.owner = chosen.owner or one.owner
            chosen.exit = chosen.exit or one.exit
        other = next((one for one in sites if (one.owner and chosen.owner and one.owner != chosen.owner) or (one.exit and chosen.exit and one.exit != chosen.exit)), None)
        if other:
            best[ident].clash = other.where
            best[ident].sites = [f"{one.where} (owner {one.owner or '-'}, exit {one.exit or '-'})" for one in sites]
    return best


def clashes(found: dict[str, Deviation], allowed: set[str]) -> list[str]:
    """The baselined ids declared more than once with other owners or exits: the baseline line hides the clash from `check`, so it is told here, every site."""
    return [f"{ident} | {len(one.sites)} declarations disagree: " + "; ".join(one.sites) for ident, one in sorted(found.items()) if one.sites and ident in allowed]


def registry() -> list[str]:
    return [line.split("#")[0].strip() for line in OWNERS.read_text().splitlines() if line.split("#")[0].strip()]


def owners() -> set[str]:
    return {line for line in registry() if "=" not in line}


def aliases() -> dict[str, str]:
    """session -> role, from the registry's `session = role` lines."""
    return {name.strip(): role.strip() for name, role in (line.split("=", 1) for line in registry() if "=" in line)}


def row_ids() -> set[str]:
    """The first column of every rows table under docs/working."""
    found = set()
    for path in (ROOT / "docs/working").glob("*rows*.md"):
        for line in path.read_text(errors="replace").splitlines():
            if line.startswith("|"):
                cell = line.split("|")[1].strip().strip("`")
                if re.fullmatch(ID, cell):
                    found.add(cell)
    return found


def baseline_lines() -> dict[str, list[str]]:
    """id -> the words after it on its baseline line."""
    found: dict[str, list[str]] = {}
    for line in BASELINE.read_text().splitlines() if BASELINE.exists() else []:
        words = line.split("#")[0].split()
        if words:
            found[words[0]] = words[1:]
    return found


def baseline_entries() -> dict[str, str]:
    """id -> its exit mark (`ID @YYYY-MM-DD`, the exit it waits for) or "". The mark lets an id whose exit comes this week sit in the baseline once, clean, until that day has passed."""
    return {ident: next((word.removeprefix("@") for word in words if word.startswith("@")), "") for ident, words in baseline_lines().items()}


def baseline_untils() -> dict[str, str]:
    """id -> the last day its baseline line covers it (`ID until YYYY-MM-DD`)."""
    return {ident: words[words.index("until") + 1] for ident, words in baseline_lines().items() if "until" in words[:-1]}


def baseline_holders() -> dict[str, str]:
    """id -> who its baseline line names (`ID until YYYY-MM-DD owner NAME`): the session that closes or renews it, where the comment names none or one that is gone."""
    return {ident: words[words.index("owner") + 1] for ident, words in baseline_lines().items() if "owner" in words[:-1]}


def baseline() -> set[str]:
    return set(baseline_entries())


def warnings(found: dict[str, Deviation], today: datetime.date, known: set[str], allowed: set[str] = frozenset(), untils: dict[str, str] | None = None, holders: dict[str, str] | None = None) -> list[str]:
    """One line per deviation whose exit passed within the grace, or whose baseline line runs out, for its owner."""
    return [line for ident, one in sorted(found.items()) if (line := one.warning(today, known, ident in allowed, (untils or {}).get(ident, ""), (holders or {}).get(ident, "")))]


def baseline_marks() -> dict[str, str]:
    return {ident: mark for ident, mark in baseline_entries().items() if mark}


def check(
    found: dict[str, Deviation], today: datetime.date, known: set[str], rows: set[str], allowed: set[str], marks: dict[str, str] | None = None, untils: dict[str, str] | None = None
) -> tuple[list[str], list[str]]:
    """(refused problems, baselined ids that are clean now). Both fail the scan: a baseline only shrinks."""
    bad, stale = [], []
    for ident, one in sorted(found.items()):
        problems = one.problems(today, known, rows)
        until = (untils or {}).get(ident, "")
        lapsed = ident in allowed and until and today.isoformat() > until
        # a baselined id is refused for its owner, and, with no `until` to cover it, for an exit that has passed
        covered = ident in allowed and not lapsed
        refused = [problem for problem in problems if problem.startswith("owner ") or not covered or (not until and problem.endswith("has passed"))]
        if refused:
            bad.append(f"{ident} | {one.where} | " + "; ".join(refused) + (f"; baselined until {until}" if lapsed else ""))
        waiting = (marks or {}).get(ident, "") >= today.isoformat()
        if not problems and ident in allowed and not one.warning(today, known) and not waiting:
            stale.append(ident)
    return bad, stale


def orphans(found: dict[str, Deviation], allowed: set[str]) -> list[str]:
    """Baseline ids no marker of the whole tree declares: a renewed or dropped marker's line goes in the same change."""
    return sorted(set(allowed) - set(found))


SWITCH_ON = re.compile(r"\.with_(?P<name>[a-z0-9_]+)\(\s*true\s*\)")
CITED = re.compile(r"\bDEVIATE\b|llvm-project/")


def unmarked_switches(texts: dict[str, str]) -> list[str]:
    """A target library that turns a Tti switch on (`.with_<field>(true)`) is a deviation unless the call, within 8 lines before it, or the field's doc comment (the 8 lines
    above `pub <field>:`) carries a `DEVIATE` marker or cites the pin's source (`llvm-project/`). `word_vectors` landed in #10168 with neither."""
    out = []
    for path, text in sorted(texts.items()):
        lines = text.splitlines()
        for number, line in enumerate(lines):
            if not (hit := SWITCH_ON.search(line)) or CITED.search("\n".join(lines[max(0, number - 8) : number + 1])):
                continue
            field = re.compile(rf"\bpub {hit['name']}:")
            documented = any(
                field.search(other) and CITED.search("\n".join(rows[max(0, at - 8) : at]))
                for rows in (one.splitlines() for one in texts.values())
                for at, other in enumerate(rows)
            )
            if not documented:
                out.append(f"{path}:{number + 1} | with_{hit['name']}(true) turns a Tti switch on with no DEVIATE marker or pin-source citation at the call or on the field")
    return out


def target_texts() -> dict[str, str]:
    return {path: (ROOT / path).read_text(errors="replace") for path in files() if path.startswith("crates/target/") and path.endswith(".rs") and "/tests/" not in path}


def list_line(one: Deviation, rows: set[str]) -> str:
    owner = one.owner or (f"unparsed: {one.raw}" if one.raw else "-")
    return f"{one.id}\t{one.where}\t{owner}\t{one.exit or '-'}\t{one.cost or '-'}\t{'row' if one.id in rows else 'no row'}"


def main(argv: list[str]) -> int:
    today = datetime.date.fromisoformat(argv[argv.index("--today") + 1]) if "--today" in argv else datetime.date.today()
    found, known, rows, allowed = declarations(), owners(), row_ids(), baseline()
    if "--list" in argv:
        for _, one in sorted(found.items()):
            print(list_line(one, rows))
    untils = baseline_untils()
    for line in warnings(found, today, known, allowed, untils, baseline_holders()):
        print("DEVIATE WARN:", line)
    for line in clashes(found, allowed):
        print("DEVIATE WARN: CLASH", line)
    bad, stale = check(found, today, known, rows, allowed, baseline_marks(), untils)
    stale += orphans(found, allowed)
    for line in bad:
        print("DEVIATE problem:", line)
    for ident in stale:
        print(f"DEVIATE {ident} is {'clean' if ident in found else 'declared by no marker'}: remove it from tools/deviate_baseline.txt")
    switches = unmarked_switches(target_texts())
    for line in switches:
        print("DEVIATE problem:", line)
    costed = [one for one in found.values() if one.cost]
    print(f"{len(found)} deviations; {len(costed)} with a measured cost, {len(found) - len(costed)} without; {len(bad)} new problems, {len(allowed)} baselined", file=sys.stderr)
    return 1 if bad or stale or switches else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
