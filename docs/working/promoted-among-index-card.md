# PROMOTED-AMONG-INDEX: argument promotion rebuilds module-wide indexes per component (card, owner m64, due 2026-12-27)

TL;DR: `argpromotion::promoted_among` rebuilds five module-wide structures for every walk component that has a promotable parameter: O(components x module). 135 Mi of 7776 Mi on QB `exec.c` (m64 -O2), 44 Mi of 2916 Mi on `array.c`.

Status 2026-12-16: landed in #11731 (bodies, naming and direct scans held per walk; exec.c compile -0.64%, `promoted_indexed` 135 to 80 Mi). Left: callee summaries (32.6 Mi), kept in the index by the next head; the rest (`direct_only_naming` 10 Mi, site map 9 Mi, `module_named` 7.5 Mi) stays.

## Cause (callgrind on llrm-llc, tip ab1b8ed931)
- `Walk::run` calls `promoted_among(.., Some(&members))` per component (273 calls on `exec.c`). When a member shapes a promotion (35 calls), it builds `direct_only` (37 Mi), `memory::callees` (37 Mi), `CallGraph::new` (21 Mi), `direct_calls` (17 Mi) and `bottom_up` (12 Mi), each over the whole module, though `among` limits the work to the component.
- `array.c`: 49 such rebuilds, 12 + 10 + 8 + 6 + 5 Mi.
- Pin: ArgumentPromotion runs per SCC in the CGSCC pass manager, over a `LazyCallGraph` built once and updated per promoted SCC.

## Plan
1. Build the five structures once per walk, update them for the functions a promotion changes (callers' call sites, callee attributes), as the pin updates its graph.
2. Counter test: module-wide scans per walk, with N components that promote: 1, not N. Fails first on the current code.
3. Identity on every implementer; compile Gi of `exec.c` before and after.
