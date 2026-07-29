# ADR 0017: IPC type bindings

**Status:** Accepted. Serializable command result and view-model types will be defined in Rust at the interface/application boundary and exported to TypeScript with `ts-rs`, with generated bindings committed and checked for drift; frontend commands will additionally validate untrusted runtime payloads where appropriate, and handwritten duplicate TypeScript models are not authoritative.
