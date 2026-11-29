# tooling_current DIR: DIR (the tooling worktree) detached at the fetched origin/$LAND_BRANCH. parity_squash.py loads before its own clean_checkout moves the worktree, so without this each cycle ran the last cycle's tooling.
. "$(dirname "${BASH_SOURCE[0]:-$0}")/branch.sh"
tooling_current() { git -C "$1" fetch -q origin $LAND_BRANCH && git -C "$1" checkout -q --detach origin/$LAND_BRANCH; }
# tooling_refresh DIR: tooling_current, or a REFUSED line (runner log and assemble.log) naming why, and failure: the caller lands nothing this cycle. A quiet line in
# assemble.log let the runner land with stale tooling while a local edit (priority.txt, waits.txt) blocked the checkout.
tooling_refresh() {
  local why
  why=$( { tooling_current "$1"; } 2>&1 ) && return 0
  echo "REFUSED: the runner's tooling did not refresh ($1 at $(git -C "$1" rev-parse --short HEAD 2>/dev/null), origin/$LAND_BRANCH): $(echo "$why" | tr '\n' ' ' | cut -c1-300); nothing lands until it is fixed" | tee -a "${LAND_TMP:-/tmp/landing}/assemble.log"
  return 1
}
