# 0008: Content-addressed cache keys with per-stage versions

Status: accepted (2026-11-28)

## Context
Results are cached in IndexedDB and as gene packs. After an algorithm fix, old results still
look valid and would be served silently.

## Decision
`CacheKey` is a blake3 hash chain: the request hash, then for each stage
`hash(previous key, stage name, Stage::version(), params)`. Bumping a stage's version changes
its key and every later key, while earlier results (such as fetched sequences) stay valid.

## Alternatives rejected
- One global app version: every deploy refetches every sequence.
- TTL only: handles upstream data changes but not our own bug fixes.

## Consequences
- Any change to a stage's output for the same input must bump `Stage::version()`.
- Upstream data refreshes are handled separately by edge cache TTLs in the proxy.
