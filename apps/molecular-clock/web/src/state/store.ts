import { writable } from "svelte/store";

export type SpeciesSet = "mammals" | "vertebrates" | "curated-50";

export type LoadStatus =
  | { kind: "idle" }
  | { kind: "running"; stage: string; fraction: number }
  | { kind: "ready" }
  | { kind: "failed"; message: string };

export interface AppState {
  gene: string | null;
  speciesSet: SpeciesSet;
  mya: number;
  site: number | null;
  status: LoadStatus;
}

/** The only shared state. Panes read from it and write to it, never to each other. */
export const app = writable<AppState>({
  gene: null,
  speciesSet: "vertebrates",
  mya: 0,
  site: null,
  status: { kind: "idle" },
});

export const selectSite = (site: number | null) => app.update((s) => ({ ...s, site }));
export const setTime = (mya: number) => app.update((s) => ({ ...s, mya }));
