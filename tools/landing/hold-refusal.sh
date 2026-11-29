#!/usr/bin/env bash
# hold-refusal.sh N SQUASH_LOG STATE HEAD BASE: records PR N's refusal at HEAD against BASE in STATE (build-queue.sh skips it until one moves), unless the squash log
# has a `RETRY:` line (parity_squash.retry_line: a tool fault or a missing landing-log line). Held, those deadlocked: the base cannot move while nothing lands.
n=$1 log=$2 state=$3 head=$4 base=$5
touch "$state"; sed -i "/^$n /d" "$state"
if grep -q '^RETRY:' "$log" 2>/dev/null; then
  echo "$n: not held: $(grep -m1 '^RETRY:' "$log" | cut -c8-); tried again next cycle"
else
  echo "$n $head $base $(date +%s)" >> "$state"
fi
