import type { UpstreamLimiter } from "./limiter";

export interface Env {
  ALLOWED_ORIGIN: string;
  UPSTREAM_LIMITER: DurableObjectNamespace<UpstreamLimiter>;
  INBOUND_LIMITER: RateLimit;
}
