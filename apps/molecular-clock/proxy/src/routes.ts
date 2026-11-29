import type { Env } from "./env";
import { error } from "./http";
import { orthologs } from "./orthologs";

/** Seconds the edge may cache each route. Sequences and divergence times rarely change. */
const DAY = 86_400;

export interface Route {
  pattern: URLPattern;
  cacheSecs: number;
  handle: (env: Env, params: Record<string, string | undefined>, url: URL) => Promise<Response>;
}

const notYet = async () => error(501, "not_implemented", "route lands in milestone 1");

/** Keep paths in sync with `mc-fetch/src/routes.rs`. */
export const ROUTES: Route[] = [
  { pattern: new URLPattern({ pathname: "/v1/orthologs/:gene" }), cacheSecs: 7 * DAY, handle: orthologs },
  { pattern: new URLPattern({ pathname: "/v1/divergence/:a/:b" }), cacheSecs: 30 * DAY, handle: notYet },
  { pattern: new URLPattern({ pathname: "/v1/structure/:uniprot" }), cacheSecs: 30 * DAY, handle: notYet },
];

export function match(url: URL): { route: Route; params: Record<string, string | undefined> } | null {
  for (const route of ROUTES) {
    const result = route.pattern.exec(url);
    if (result) return { route, params: result.pathname.groups };
  }
  return null;
}
