# ADR 0015: Temporal semantics

**Status:** Accepted. Forge will store recorded instants in UTC while retaining effective local dates, IANA timezone identifiers, local period keys, week start, and schedule revision identity; due windows are generated from the effective schedule timezone, and a later profile timezone change cannot move or reinterpret a previously completed occurrence’s effective local date.
