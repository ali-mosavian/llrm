#!/usr/bin/env bash
# holds.sh list [N...]  every PR the queue skips, with the state file and head that skip it.
# holds.sh clear N...   drops PR N from every state file at once (refused.state, its .retries, held.state): clearing one left the PR skipped by the other.
# waits.txt is an owner's hold, not a refusal: it stays.
dir=${LAND_TMP:-/tmp/landing}
files=("${REFUSED_STATE:-$dir/refused.state}" "${REFUSED_STATE:-$dir/refused.state}.retries" "${HELD_STATE:-$dir/held.state}")
case $1 in
  list)
    shift
    for f in "${files[@]}"; do
      [ -f "$f" ] || continue
      awk -v f="$(basename "$f")" -v want="$*" 'BEGIN { n = split(want, w, " "); for (i = 1; i <= n; i++) pick[w[i]] = 1 }
        NF && (n == 0 || ($1 in pick)) { printf "#%s\t%s\t%s\n", $1, f, $0 }' "$f"
    done | sort -t$'\t' -k1,1V -k2,2 ;;
  clear)
    shift
    [ $# -gt 0 ] || { echo "usage: holds.sh clear N..." >&2; exit 2; }
    for n in "$@"; do
      for f in "${files[@]}"; do
        [ -f "$f" ] && grep -q "^$n " "$f" && { sed -i "/^$n /d" "$f"; echo "#$n: cleared from $(basename "$f")"; }
      done
    done ;;
  *) echo "usage: holds.sh list [N...] | clear N..." >&2; exit 2 ;;
esac
