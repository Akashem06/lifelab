# lifelab

Rust core compiled to WebAssembly under a thin Svelte UI, in one Cargo workspace.
Only Molecular Clock (MC) lives here today; Neuron Simulator joins later.

## Layout

- `crates/` shared by all apps: `bio-core`, `numerics`, `render-core`, `worker-bridge`
- `apps/molecular-clock/crates/` one crate per pipeline stage
- `apps/molecular-clock/proxy/` Cloudflare Worker in front of upstream APIs
- `apps/molecular-clock/web/` Svelte + Vite UI
- `docs/adr/` architecture decisions. Read before changing anything they cover.
- `docs/architecture.svg` system diagram

## Layering rules (enforced by review, partly by the dependency graph)

| Crate | Owns | May depend on | Never |
|---|---|---|---|
| mc-model | Domain + wire + protocol types | bio-core, worker-bridge | Compute beyond invariants |
| mc-fetch | DataSource trait, routes, decoding, retry policy | mc-model | Parsing that belongs in bio-core; owning a transport |
| mc-align | Gotoh, progressive MSA, codon threading | mc-model, numerics | I/O or UI |
| mc-phylo | Distances, NJ, models, pruning, branch optimization | mc-model, numerics | Time or the slider |
| mc-ancestral | Marginal posteriors | mc-phylo | Colors or display |
| mc-timeline | t -> lineages, sequences, events | mc-model | Recompute likelihoods |
| mc-pipeline | Stage order, progress, cancel, cache keys | all of the above | Touch the DOM |
| mc-wasm | JS-facing adapters | mc-pipeline, worker-bridge | Contain logic |
| mc-cli | Native entry, packs, benchmarks | mc-pipeline | Logic the web build lacks |

Rules:
- Algorithm crates do no I/O. Inject `DataSource`, `ProgressSink`, `CancelToken`, RNG seeds.
- Only `mc-wasm` depends on `wasm-bindgen` / `js-sys`.
- Long loops call `cancel.check()?` between chunks (ADR 0006).
- Changing a stage's output for the same input means bumping `Stage::version()` (ADR 0008).
- Parallelism only behind the `parallel` feature (ADR 0007).
- Proxy JSON shapes live in `mc-model::wire`; regenerate TS with `cargo test -p mc-model --features ts`.

## Conventions

- Libraries: `thiserror` errors. `anyhow` only in `mc-cli`.
- No `unwrap`/`expect` outside tests (clippy warns, CI denies).
- Tests: golden fixtures in `apps/molecular-clock/tests/fixtures`, proptest for invariants,
  simulation tests (`tests/simulated`) as ground truth for phylo and ancestral code.

## Commands

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p mc-cli -- run RHO --compare apps/molecular-clock/tests/fixtures/rho_ensembl_genetree.nwk  # proxy must be running
sh scripts/fetch-fixtures.sh  # refresh RHO fixtures from Ensembl via the local proxy
cd apps/molecular-clock/web && npm run wasm && npm run dev
cd apps/molecular-clock/proxy && npm run dev
```
