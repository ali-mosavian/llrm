#!/usr/bin/env bash
# hold-refusal.sh N SQUASH_LOG STATE HEAD BASE: records PR N's refusal at HEAD against BASE in STATE (build-queue.sh skips it until one moves), unless the squash log
# has a `RETRY:` line (parity_squash.retry_line: a tool fault or a missing landing-log line). Held, those deadlocked: the base cannot move while nothing lands.
# A fault that persists is held after RETRY_LIMIT tries in a row at the same head and base (STATE.retries counts them): each try costs a build.
RETRY_LIMIT=${RETRY_LIMIT:-3}
n=$1 log=$2 state=$3 head=$4 base=$5 tries=$3.retries
touch "$state" "$tries"; sed -i "/^$n /d" "$state"
fault=$(grep -m1 '^RETRY:' "$log" 2>/dev/null | cut -c8-)
count=$(awk -v n="$n" -v h="$head" -v b="$base" '$1 == n && $2 == h && $3 == b { print $4 }' "$tries")
sed -i "/^$n /d" "$tries"
if [ -n "$fault" ] && [ $(( ${count:-0} + 1 )) -lt "$RETRY_LIMIT" ]; then
  echo "$n $head $base $(( ${count:-0} + 1 ))" >> "$tries"
  echo "$n: not held: $fault; tried again next cycle ($(( ${count:-0} + 1 )) of $RETRY_LIMIT)"
else
  [ -n "$fault" ] && echo "$n: HELD after $RETRY_LIMIT tool faults in a row at this head and base: $fault; the owner of the fault fixes it"
  echo "$n $head $base $(date +%s)" >> "$state"
fi
