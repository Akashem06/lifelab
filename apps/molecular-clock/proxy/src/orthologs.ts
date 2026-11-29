import type { Env } from "./env";
import { error, json } from "./http";
import { politeFetch } from "./limiter";
import { REFERENCE_SPECIES, SPECIES_SETS } from "./species";
import type { OrthologRecord } from "./wire/OrthologRecord";
import type { OrthologsResponse } from "./wire/OrthologsResponse";

interface Member {
  species: string;
  taxon_id: number;
  protein_id: string;
  perc_id: number;
  seq: string;
}

interface Homology {
  source: Member;
  target: Member;
}

type Failed = { ok: false; response: Response };
type Fetched = { ok: true; homologies: Homology[] } | Failed;

const GENE = /^[A-Z0-9-]{1,32}$/;

export async function orthologs(
  env: Env,
  params: Record<string, string | undefined>,
  url: URL,
): Promise<Response> {
  const gene = (params.gene ?? "").toUpperCase();
  const setName = url.searchParams.get("set") ?? "vertebrates";
  const species = SPECIES_SETS[setName];
  if (!GENE.test(gene)) return error(400, "bad_gene", `invalid gene symbol ${params.gene}`);
  if (!species) return error(400, "bad_species_set", `unknown species set ${setName}`);

  const geneId = await lookup(env, gene);
  if (!geneId.ok) return geneId.response;

  const targets = species.filter((s) => s !== REFERENCE_SPECIES);
  const [protein, cds] = await Promise.all([
    homologies(env, geneId.id, targets, "protein"),
    homologies(env, geneId.id, targets, "cds"),
  ]);
  if (!protein.ok) return protein.response;
  if (!cds.ok) return cds.response;
  const reference = protein.homologies[0]?.source;
  if (!reference) return error(404, "not_found", `no orthologs for ${gene}`);

  const cdsById = new Map<string, string>();
  for (const h of cds.homologies) {
    cdsById.set(h.target.protein_id, h.target.seq);
    cdsById.set(h.source.protein_id, h.source.seq);
  }
  const best = bestPerSpecies(protein.homologies);
  const records: OrthologRecord[] = [record(reference, cdsById)];
  for (const s of targets) {
    const member = best.get(s);
    if (member) records.push(record(member, cdsById));
  }

  const body: OrthologsResponse = { gene, species_set: setName, records };
  return json(body);
}

/** Symbols can be aliases of several genes; lookup picks the one officially named `gene`. */
async function lookup(env: Env, gene: string): Promise<{ ok: true; id: string } | Failed> {
  const res = await politeFetch(env, "ensembl", `/lookup/symbol/${REFERENCE_SPECIES}/${gene}`);
  const failed = upstreamFailure(res, gene);
  if (failed) return failed;
  const body = (await res.json()) as { id?: string };
  return body.id ? { ok: true, id: body.id } : notFound(gene);
}

async function homologies(
  env: Env,
  geneId: string,
  targets: string[],
  sequence: "protein" | "cds",
): Promise<Fetched> {
  const query = [
    "type=orthologues",
    `sequence=${sequence}`,
    "aligned=0",
    ...targets.map((t) => `target_species=${t}`),
  ].join(";");
  const res = await politeFetch(env, "ensembl", `/homology/id/${REFERENCE_SPECIES}/${geneId}?${query}`);
  const failed = upstreamFailure(res, geneId);
  if (failed) return failed;
  const body = (await res.json()) as { data?: { homologies?: Homology[] }[] };
  return { ok: true, homologies: body.data?.[0]?.homologies ?? [] };
}

function upstreamFailure(res: Response, what: string): Failed | null {
  if (res.ok) return null;
  if (res.status === 400 || res.status === 404) return notFound(what);
  if (res.status === 429) {
    const retry = Number(res.headers.get("Retry-After") ?? "5");
    return { ok: false, response: error(429, "upstream_busy", "Ensembl rate limit", retry) };
  }
  return { ok: false, response: error(502, "upstream_error", `Ensembl returned ${res.status}`) };
}

function notFound(what: string): Failed {
  return { ok: false, response: error(404, "not_found", `Ensembl has no gene ${what}`) };
}

/** One ortholog per species: the copy matching the most of the reference protein. */
function bestPerSpecies(homologies: Homology[]): Map<string, Member> {
  const best = new Map<string, Homology>();
  for (const h of homologies) {
    const current = best.get(h.target.species);
    if (!current || h.source.perc_id > current.source.perc_id) best.set(h.target.species, h);
  }
  return new Map([...best].map(([s, h]) => [s, h.target]));
}

function record(member: Member, cdsById: Map<string, string>): OrthologRecord {
  return {
    species: member.species,
    taxon_id: member.taxon_id,
    protein_id: member.protein_id,
    protein: member.seq,
    cds: cdsById.get(member.protein_id) ?? "",
  };
}
