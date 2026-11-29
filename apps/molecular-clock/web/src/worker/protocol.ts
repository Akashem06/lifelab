import type { SpeciesSet } from "../state/store";

/**
 * Mirrors `mc_model::protocol`. Every message carries the request id, so the
 * client drops replies from a cancelled run. Cancellation is a shared flag.
 */
export type Command = {
  id: number;
  type: "LoadGene";
  symbol: string;
  species_set: SpeciesSet;
  proxy_base: string;
  cancel: Int32Array | null;
};

export type Event = { id: number } & (
  | { type: "Progress"; stage: string; fraction: number }
  | { type: "Ready"; timeline: Uint8Array }
  | { type: "Failed"; message: string }
);
