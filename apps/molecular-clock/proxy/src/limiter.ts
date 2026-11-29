import { DurableObject } from "cloudflare:workers";

import type { Env } from "./env";
import { UPSTREAMS, type UpstreamName } from "./upstreams";

const MAX_WAIT_MS = 10_000;

/**
 * One instance per upstream, so every proxy isolate worldwide shares one token
 * bucket. Callers reserve a token and sleep for the returned delay; the object
 * never holds connections open itself.
 */
export class UpstreamLimiter extends DurableObject<Env> {
  private tokens: number | null = null;
  private refilledAt = Date.now();

  /** Milliseconds to wait before calling upstream, or null if the queue is too long. */
  reserve(name: UpstreamName): number | null {
    const { ratePerSec, burst } = UPSTREAMS[name];
    const now = Date.now();
    const refill = ((now - this.refilledAt) / 1000) * ratePerSec;
    this.tokens = Math.min(burst, (this.tokens ?? burst) + refill);
    this.refilledAt = now;

    const waitMs = this.tokens >= 1 ? 0 : ((1 - this.tokens) / ratePerSec) * 1000;
    if (waitMs > MAX_WAIT_MS) return null;
    this.tokens -= 1;
    return waitMs;
  }
}

export async function politeFetch(env: Env, name: UpstreamName, path: string): Promise<Response> {
  const limiter = env.UPSTREAM_LIMITER.get(env.UPSTREAM_LIMITER.idFromName(name));
  const waitMs = await limiter.reserve(name);
  if (waitMs === null) {
    return new Response("upstream busy", { status: 429, headers: { "Retry-After": "5" } });
  }
  if (waitMs > 0) await new Promise((r) => setTimeout(r, waitMs));
  return fetch(`${UPSTREAMS[name].base}${path}`, {
    headers: { Accept: "application/json", "User-Agent": "molecular-clock-proxy" },
  });
}
