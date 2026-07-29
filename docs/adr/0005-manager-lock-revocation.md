# ADR 0005: Manager lock revocation

**Status:** Accepted. An owner may revoke manager lock consent at any time, and synchronization will immediately release every active lock derived from that consent while preserving an append-only audit record; Forge will not implement irrevocable lock periods without a separately specified consent model and product/legal review.
