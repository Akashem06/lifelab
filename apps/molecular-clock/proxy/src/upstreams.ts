export type UpstreamName = "ensembl" | "ncbi" | "uniprot" | "alphafold" | "timetree";

export interface Upstream {
  base: string;
  ratePerSec: number;
  burst: number;
}

export const UPSTREAMS: Record<UpstreamName, Upstream> = {
  ensembl: { base: "https://rest.ensembl.org", ratePerSec: 12, burst: 12 },
  ncbi: { base: "https://api.ncbi.nlm.nih.gov/datasets/v2", ratePerSec: 3, burst: 3 },
  uniprot: { base: "https://rest.uniprot.org", ratePerSec: 10, burst: 10 },
  alphafold: { base: "https://alphafold.ebi.ac.uk/api", ratePerSec: 10, burst: 10 },
  timetree: { base: "https://timetree.org/api", ratePerSec: 2, burst: 2 },
};
