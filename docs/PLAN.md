# Plan

## Milestone 0: skeleton (done)

- [x] Workspace, toolchain, lints, CI
- [x] Shared crates: bio-core (FASTA, codons), numerics, render-core, worker-bridge
- [x] Molecular Clock crates wired with the layering from CLAUDE.md
- [x] Proxy Worker with inbound limit, edge cache, Durable Object upstream limiter
- [x] Svelte shell, compute worker client, main-thread TimelineView
- [x] ADRs 0001 to 0008

## Milestone 1: CLI skeleton

Goal: `mclock run RHO --set vertebrates` prints a Newick tree for 10 vertebrates that matches
the Ensembl gene tree topology. (RHO, not HBB: Ensembl Compara has no HBB orthologs in 6 of
the 10 species.)

- [x] `numerics::optimize::brent`
- [x] BLOSUM62 table in `mc-align::scoring`
- [x] `mc-align::pairwise::global` (Gotoh), hand-checked cases plus property tests
- [x] `mc-align::progressive::align` (UPGMA guide tree, profile merges, refinement)
- [x] `mc-phylo::nj::neighbor_joining`, checked against a textbook example
- [x] `mc-phylo::compare::robinson_foulds` and `Tree::from_newick`
- [x] Native `DataSource` for the CLI (ureq against the proxy)
- [x] Proxy `/v1/orthologs/:gene` on Ensembl REST via `politeFetch`
- [ ] Compare against Ensembl's published gene tree: RF = 4 of 14. Every well-supported
      clade matches; NJ and Ensembl disagree only on the placental root (internal branches
      under 0.01). Decide whether that is done or waits for likelihood in milestone 2.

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
