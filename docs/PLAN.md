# Plan

## Milestone 0: skeleton (done)

- [x] Workspace, toolchain, lints, CI
- [x] Shared crates: bio-core (FASTA, codons), numerics, render-core, worker-bridge
- [x] Molecular Clock crates wired with the layering from CLAUDE.md
- [x] Proxy Worker with inbound limit, edge cache, Durable Object upstream limiter
- [x] Svelte shell, compute worker client, main-thread TimelineView
- [x] ADRs 0001 to 0008

## Milestone 1: CLI skeleton

Goal: `mclock run HBB --set vertebrates` prints a Newick tree for 10 vertebrates that matches
the Ensembl gene tree topology.

- [ ] `numerics::optimize::brent`
- [ ] BLOSUM62 table in `mc-align::scoring`
- [ ] `mc-align::pairwise::global` (Gotoh), golden tests against hand-checked fixtures
- [ ] `mc-align::progressive::align` with refinement
- [ ] `mc-phylo::nj::neighbor_joining`, checked against a textbook example
- [ ] Native `DataSource` for the CLI (reqwest against the proxy)
- [ ] Proxy `/v1/orthologs/:gene` on Ensembl REST via `politeFetch`
- [ ] Compare against Ensembl's published gene tree

## Milestone 2: likelihood and ancestors

- [ ] `numerics::eigen::decompose_reversible`
- [ ] HKY and LG models; gamma rate categories
- [ ] Felsenstein pruning over site patterns; branch optimization
- [ ] Marginal reconstruction (down-pass, up-pass)
- [ ] Sequence simulator down a known tree in `tests/simulated`; recovery tests
- [ ] Codon threading
- [ ] Criterion benchmarks; decide on WASM threads (ADR 0007)

## Milestone 3: first web build

- [ ] Wire ComputeClient into the UI with progress per stage
- [ ] Tree and alignment panes (canvas first, wgpu when needed) linked through the store
- [ ] IndexedDB cache keyed by `CacheKey` chain
- [ ] Playwright smoke test in CI

## Milestone 4: time slider

- [ ] TimeTree calibration in the proxy and `mc-timeline::build`
- [ ] `Timeline::state_at`, event feed, site history on click
- [ ] Compact binary timeline format (replace JSON bytes)

## Milestone 5: polish and publish

- [ ] Structure pane (Mol*, AlphaFold DB)
- [ ] Two story-mode tours with shareable URLs
- [ ] Gene packs built by `mclock pack`, served from R2
- [ ] Deploy web to Cloudflare Pages, proxy to Workers
