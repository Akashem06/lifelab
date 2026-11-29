# 0005: No message broker, no database

Status: accepted (2026-11-28)

## Context
Traffic is a user waiting on one request and response at low volume. All data is public and
effectively immutable. Shared stories are encoded in the URL.

## Decision
- No broker. The Durable Object limiter already serializes and paces upstream calls.
- No database. Storage is IndexedDB (browser), Cloudflare edge cache (API responses), and R2
  (gene packs).

## Revisit when
- User accounts, saved workspaces or user-authored stories: add D1.
- Server-side bulk pack builds: add Cloudflare Queues.
