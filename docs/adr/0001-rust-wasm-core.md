# 0001: Rust core compiled to WebAssembly

Status: accepted (2026-11-28)

## Context
The pipeline is CPU-heavy numerics (O(nm) alignment, O(sites x nodes x states^2) likelihood)
that must run in the browser and natively for pack building and benchmarks.

## Decision
All logic is Rust in a Cargo workspace, one crate per stage. `wasm-bindgen` exposes a small
API from `mc-wasm`. The UI is Svelte + TypeScript.

## Consequences
- Native tests and criterion benchmarks for every algorithm.
- The dependency graph enforces layering.
- Two toolchains (cargo + npm) in CI.
