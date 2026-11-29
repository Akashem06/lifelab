# lifelab

Interactive biology simulations with a Rust core compiled to WebAssembly.

**Molecular Clock**: pick a gene and scrub it backward through 500 million years of animal
history, using real sequences and reconstructed ancestors.

![System diagram](docs/architecture.svg)

## Quick start

```sh
rustup show                       # installs the pinned toolchain + wasm32 target
cargo test --workspace
cargo install wasm-pack
cd apps/molecular-clock/web && npm ci && npm run wasm && npm run dev
```

See [docs/PLAN.md](docs/PLAN.md) for milestones and [docs/adr](docs/adr) for design decisions.
