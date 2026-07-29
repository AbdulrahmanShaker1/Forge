# ADR 0006: Database-at-rest encryption

**Status:** Accepted. Phase 0 and the MVP will rely on available Windows device/storage encryption, keep authentication and cryptographic secrets outside SQLite, and make no claim that the database itself is encrypted; persistence will remain behind repository interfaces so SQLCipher or an equivalent can be evaluated at the 1.0 security checkpoint without changing domain or application services.
