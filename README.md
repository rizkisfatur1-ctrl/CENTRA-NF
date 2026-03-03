# CENTRA-NF Language

This repository hosts the **CENTRA-NF** domain-specific language designed for data center optimization, high-performance compression, multimedia processing, and long-running systems.

## Workspace Structure

- `crates/cnf-compiler/` – Compiler frontend (lexer, parser, AST, IR)
- `crates/cnf-runtime/` – Runtime engine (buffers, DAG, scheduler)
- `crates/cnf-security/` – Security and integrity audit
- `crates/cobol-protocol-v153/` – CORE-FROZEN protocol; do not modify
- `docs/` – Specifications
- `examples/` – Sample `.cnf` source files

## Getting Started

Run `cargo check --all` and `cargo test --all` from workspace root to build and exercise the crates. The example in `examples/simple.cnf` demonstrates a minimal CNF program.

The runtime includes a placeholder 8-layer DAG (`crates/cnf-runtime/src/dag.rs`) and a deterministic scheduler (`crates/cnf-runtime/src/scheduler.rs`) which execute nodes layer-by-layer.

Language semantics now support structured environment entries (key/value), typed data declarations, and the compiler frontend reflects these in its AST and IR.

> **Note**: The development container may not have the Rust toolchain installed; tests cannot run until it's available.