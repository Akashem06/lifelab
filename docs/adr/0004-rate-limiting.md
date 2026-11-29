# 0004: Two-sided rate limiting at the proxy

Status: accepted (2026-11-28)

## Context
All users share the proxy's egress IP. Ensembl allows about 15 req/s and NCBI 3 req/s without a
key; exceeding them gets the proxy blocked for everyone. Workers run as many isolates with no
shared memory, so an in-memory counter cannot enforce a global limit.

## Decision
- Outbound: one `UpstreamLimiter` Durable Object per upstream holds a token bucket. Callers
  reserve a token and sleep for the returned delay. Reservations over 10 s return 429.
- Inbound: Cloudflare rate-limit binding, 60 req/min per client IP. Approximate per location,
  which is fine for abuse protection.
- Edge cache checked first, so cached responses cost no upstream or inbound quota.
- Client: `mc-fetch::RetryPolicy` does exponential backoff with full jitter and honors
  `Retry-After`.

## Alternatives rejected
- Rate-limit binding for outbound: per-location counts can sum past upstream limits.
- Cache only: one burst of misses can still get the proxy blocked.
- Client-side only: 100 polite clients are still 100x the rate.

## Consequences
- A few ms added latency per uncached call for the Durable Object round trip.
- Limits live in `proxy/src/upstreams.ts`, set below published limits for headroom.
