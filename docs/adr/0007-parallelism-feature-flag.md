# 0007: Parallelism behind a cargo feature

Status: accepted (2026-11-28)

## Context
Pairwise alignment (n^2/2 independent pairs) and likelihood (independent site patterns) are
data-parallel and suit rayon. WASM threads via wasm-bindgen-rayon need nightly Rust,
`-Z build-std`, atomics target features and cross-origin isolation.

## Decision
`mc-align`, `mc-phylo` and `mc-pipeline` expose a `parallel` feature that enables rayon.
`mc-cli` enables it by default. The WASM build stays stable and single-threaded until a
milestone 2 benchmark shows threads are worth the toolchain cost.

## Consequences
- Code must be correct with and without the feature; CI builds both.
- Pipelines use data parallelism inside stages, not channels between stages, since each stage
  needs the previous stage's full output.
