import type { SpeciesSet } from "../state/store";
import type { Command, Event } from "./protocol";

const spawn = () => new Worker(new URL("./compute.worker.ts", import.meta.url), { type: "module" });

/**
 * Owns the compute worker. Cancels through a SharedArrayBuffer flag when the
 * page is cross-origin isolated, otherwise by terminating the worker.
 */
export class ComputeClient {
  private worker = spawn();
  private cancelFlag: Int32Array | null = null;
  private current = 0;
  private busy = false;

  constructor(
    private readonly proxyBase: string,
    private readonly onEvent: (event: Event) => void,
  ) {
    this.listen();
  }

  load(symbol: string, speciesSet: SpeciesSet) {
    if (this.busy) this.cancel();
    this.busy = true;
    this.cancelFlag = crossOriginIsolated ? new Int32Array(new SharedArrayBuffer(4)) : null;
    const command: Command = {
      id: ++this.current,
      type: "LoadGene",
      symbol,
      species_set: speciesSet,
      proxy_base: this.proxyBase,
      cancel: this.cancelFlag,
    };
    this.worker.postMessage(command);
  }

  cancel() {
    if (this.cancelFlag) {
      Atomics.store(this.cancelFlag, 0, 1);
    } else {
      this.worker.terminate();
      this.worker = spawn();
      this.listen();
    }
    this.busy = false;
  }

  private listen() {
    this.worker.onmessage = ({ data }: MessageEvent<Event>) => {
      if (data.id !== this.current) return;
      if (data.type !== "Progress") this.busy = false;
      this.onEvent(data);
    };
  }
}
