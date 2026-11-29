#!/usr/bin/env bash
# Regression: a tool fault (a gh 504, a crash) or a missing landed.log line held 11007/11017/11019/11020 against base 80fe6405d6, which could not move while nothing
# landed; and a fault that persists must not cost a build every cycle forever.
h=$(dirname "$0")/hold-refusal.sh; d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
printf '#1: REFUSED: the batch crashed (a tool fault, not this PR): CalledProcessError\nRETRY: the batch crashed\n' > $d/fault.log
printf '#2: REFUSED: the batch fails llrm-codegen tests\n' > $d/red.log
echo "1 oldhead oldbase 1" > $d/state
RETRY_LIMIT=3 "$h" 1 $d/fault.log $d/state head1 base >/dev/null
"$h" 2 $d/red.log $d/state head2 base >/dev/null
[ "$(cut -d' ' -f1-3 $d/state)" = "2 head2 base" ] || { echo "FAIL: a tool fault was held at once: $(cat $d/state)"; exit 1; }
RETRY_LIMIT=3 "$h" 1 $d/fault.log $d/state head1 base >/dev/null
grep -q "^1 " $d/state && { echo "FAIL: held after 2 of 3"; exit 1; }
out=$(RETRY_LIMIT=3 "$h" 1 $d/fault.log $d/state head1 base)
grep -q "^1 head1 base " $d/state && [[ $out == *"HELD after 3 tool faults"*"the batch crashed"* ]] && echo PASS || { echo "FAIL: not held after 3: $out / $(cat $d/state)"; exit 1; }
