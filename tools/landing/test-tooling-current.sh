#!/usr/bin/env bash
# Regression: alone and assemble ran parity_squash.py from a worktree that the previous cycle's clean_checkout left behind, so every tooling merge (#5120, #5123) took effect one cycle late.
here=$(cd "$(dirname "$0")" && pwd); source "$here/tooling-current.sh"
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT; cd "$d"
git init -q --bare o.git; git clone -q o.git w 2>/dev/null; cd w; git config user.email t@t; git config user.name t
mkdir -p tools/landing; git checkout -q -b release/next; echo 1 > tools/f; git add .; git commit -qm one; old=$(git rev-parse HEAD); git push -q origin release/next
git checkout -q --detach; echo 2 > tools/f; git commit -qam two; git push -q origin HEAD:release/next; new=$(git rev-parse HEAD); git checkout -q --detach "$old"
tooling_current "$d/w" >/dev/null 2>&1
[ "$(git -C "$d/w" rev-parse HEAD)" = "$new" ] || { echo "FAIL: the tooling worktree stayed one merge behind origin/release/next"; exit 1; }
grep -n 'tooling_refresh\|alone_filter "' "$here/queue-runner.sh" | awk -F: '/tooling_refresh/{t=$1} /alone_filter "/{a=$1} END{exit !(t && a && t<a)}' || { echo "FAIL: queue-runner does not refresh the tooling before alone_filter"; exit 1; }
# Regression: a local edit that blocked the checkout left the runner on stale tooling with one quiet line in assemble.log; it must stop and say so.
git checkout -q --detach "$new"; echo 3 > tools/f; git commit -qam three; git push -q origin HEAD:release/next; git checkout -q --detach "$new"; echo local > tools/f
out=$(LAND_TMP=$d tooling_refresh "$d/w"); rc=$?
[ $rc -ne 0 ] && [[ $out == REFUSED:*"did not refresh"*"tools/f"* ]] || { echo "FAIL: a dirty tooling worktree did not stop the runner: rc $rc, $out"; exit 1; }
echo PASS tooling-current
