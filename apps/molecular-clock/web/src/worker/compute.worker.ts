import init, { load_gene } from "../wasm/mc_wasm.js";
import type { Command, Event } from "./protocol";

const ready = init();
const post = (event: Event, transfer: Transferable[] = []) =>
  (self as unknown as Worker).postMessage(event, transfer);

async function fetchText(url: string) {
  const res = await fetch(url);
  const retry = res.headers.get("Retry-After");
  return { status: res.status, body: await res.text(), retry_after_secs: retry ? Number(retry) : null };
}

self.onmessage = async ({ data }: MessageEvent<Command>) => {
  await ready;
  const { id } = data;
  const cancel = data.cancel ?? new Int32Array(1);
  try {
    const bytes = await load_gene(
      data.symbol,
      data.species_set,
      data.proxy_base,
      fetchText,
      (p: { stage: string; fraction: number }) => post({ id, type: "Progress", ...p }),
      cancel,
    );
    post({ id, type: "Ready", timeline: bytes }, [bytes.buffer]);
  } catch (err) {
    post({ id, type: "Failed", message: String(err) });
  }
};
