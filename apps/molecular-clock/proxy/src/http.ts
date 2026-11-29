import type { ErrorResponse } from "./wire/ErrorResponse";

export function corsHeaders(origin: string): HeadersInit {
  return {
    "Access-Control-Allow-Origin": origin,
    "Access-Control-Allow-Methods": "GET, OPTIONS",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
  };
}

export function json(body: unknown, status = 200, cacheSecs = 0): Response {
  const headers: HeadersInit = { "Content-Type": "application/json" };
  if (cacheSecs > 0) headers["Cache-Control"] = `public, max-age=${cacheSecs}`;
  return new Response(JSON.stringify(body), { status, headers });
}

export function error(status: number, code: string, message: string, retryAfter?: number): Response {
  const body: ErrorResponse = { code, message, retry_after_secs: retryAfter ?? null };
  const res = json(body, status);
  if (retryAfter !== undefined) res.headers.set("Retry-After", String(retryAfter));
  return res;
}
