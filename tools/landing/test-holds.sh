#!/usr/bin/env bash
# Regression: a refusal writes refused.state (and .retries) and the runner writes held.state; clearing one file left the PR skipped by the other (#N hold "cleared", still not queued).
here=$(dirname "$0"); d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
export LAND_TMP=$d
printf '#7: REFUSED: the batch fails llrm-codegen tests\n' > $d/sq-7.log
"$here/hold-refusal.sh" 7 $d/sq-7.log $d/refused.state head7 base >/dev/null
printf '7 head7\n8 head8\n' > $d/held.state
printf '#9: REFUSED: crashed\nRETRY: crashed\n' > $d/sq-9.log
RETRY_LIMIT=3 "$here/hold-refusal.sh" 9 $d/sq-9.log $d/refused.state head9 base >/dev/null
listed=$("$here/holds.sh" list 7)
[[ $listed == *"refused.state"* && $listed == *"held.state"* ]] || { echo "FAIL: list 7 misses a file: $listed"; exit 1; }
"$here/holds.sh" clear 7 9 >/dev/null
[ -z "$("$here/holds.sh" list 7 9)" ] || { echo "FAIL: still held: $("$here/holds.sh" list 7 9)"; exit 1; }
[[ $("$here/holds.sh" list) == "#8"*"held.state"* ]] || { echo "FAIL: cleared another PR: $("$here/holds.sh" list)"; exit 1; }
echo PASS
