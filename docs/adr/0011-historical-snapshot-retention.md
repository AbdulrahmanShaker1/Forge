# ADR 0011: Historical-snapshot retention

**Status:** Accepted. Forge will not automatically purge superseded non-award report or prediction snapshots until a reviewed retention policy exists; evidence referenced by awards is permanent, and any later compaction policy must remain local-first, preserve user ownership, and distinguish original historical snapshots from recalculated results.
