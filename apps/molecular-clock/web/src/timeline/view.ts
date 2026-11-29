import init, { TimelineView } from "../wasm/mc_wasm.js";

const ready = init();

/** Main-thread timeline: slider queries are synchronous lookups, never worker round trips. */
export async function openTimeline(bytes: Uint8Array): Promise<TimelineView> {
  await ready;
  return new TimelineView(bytes);
}
