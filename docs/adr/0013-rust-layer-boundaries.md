# ADR 0013: Rust layer boundaries

**Status:** Accepted. The Rust implementation will use separate local crates rooted under `src-tauri/src/domain`, `application`, `infrastructure`, and `interface`, with the Tauri root crate acting as composition root: domain has no Forge-layer or I/O dependencies, application depends only on domain and declares ports, infrastructure depends on application/domain to implement those ports, interface depends on application and Tauri, and automated Cargo-metadata checks will reject forbidden direct dependencies.
