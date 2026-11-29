#!/usr/bin/env bash
# Regression: a tool fault (a gh 504, a crash) or a missing landed.log line held 11007/11017/11019/11020 against base 80fe6405d6, which could not move while nothing landed.
h=$(dirname "$0")/hold-refusal.sh; d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
printf '#1: REFUSED: the batch crashed (a tool fault, not this PR): CalledProcessError\nRETRY: the batch crashed\n' > $d/fault.log
printf '#2: REFUSED: the batch fails llrm-codegen tests\n' > $d/red.log
echo "1 oldhead oldbase 1" > $d/state
"$h" 1 $d/fault.log $d/state head1 base >/dev/null
"$h" 2 $d/red.log $d/state head2 base >/dev/null
[ "$(cut -d' ' -f1-3 $d/state)" = "2 head2 base" ] && echo PASS || { echo "FAIL: $(cat $d/state)"; exit 1; }
