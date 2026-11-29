import type { Env } from "./env";
import { corsHeaders, error } from "./http";
import { match } from "./routes";

export { UpstreamLimiter } from "./limiter";

export default {
  async fetch(request: Request, env: Env, ctx: ExecutionContext): Promise<Response> {
    const cors = corsHeaders(env.ALLOWED_ORIGIN);
    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: cors });
    if (request.method !== "GET") return withCors(error(405, "method_not_allowed", "GET only"), cors);

    const response = await handle(request, env, ctx);
    return withCors(response, cors);
  },
} satisfies ExportedHandler<Env>;

async function handle(request: Request, env: Env, ctx: ExecutionContext): Promise<Response> {
  const url = new URL(request.url);
  const matched = match(url);
  if (!matched) return error(404, "not_found", `no route for ${url.pathname}`);

  const cache = caches.default;
  const cached = await cache.match(request);
  if (cached) return cached;

  const client = request.headers.get("CF-Connecting-IP") ?? "unknown";
  const { success } = await env.INBOUND_LIMITER.limit({ key: client });
  if (!success) return error(429, "rate_limited", "too many requests", 60);

  const response = await matched.route.handle(env, matched.params, url);
  if (response.ok) {
    response.headers.set("Cache-Control", `public, max-age=${matched.route.cacheSecs}`);
    ctx.waitUntil(cache.put(request, response.clone()));
  }
  return response;
}

function withCors(response: Response, cors: HeadersInit): Response {
  const out = new Response(response.body, response);
  for (const [k, v] of Object.entries(cors)) out.headers.set(k, v);
  return out;
}
