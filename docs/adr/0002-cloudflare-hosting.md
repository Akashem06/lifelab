# 0002: Cloudflare Pages and Workers for hosting

Status: accepted (2026-11-28)

## Context
WASM threads need SharedArrayBuffer, which needs cross-origin isolation (COOP/COEP headers).
GitHub Pages cannot set headers. Upstream APIs need a CORS-adding proxy.

## Decision
Web on Cloudflare Pages (`public/_headers` sets COOP/COEP). Proxy on Cloudflare Workers.
Gene packs on R2.

## Consequences
- COEP `require-corp` means every cross-origin asset (Mol* CDN, AlphaFold models) must be
  served with CORP/CORS headers or through our proxy.
- One vendor for edge cache, rate limiting, Durable Objects and object storage.
