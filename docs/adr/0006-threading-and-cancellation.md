# 0006: Compute worker, main-thread timeline, shared-flag cancellation

Status: accepted (2026-11-28)

## Context
The UI thread must never run heavy compute. A worker busy in synchronous WASM cannot process
incoming messages, so a "Cancel" message would queue behind the job it should stop. Slider
queries must not wait behind a new pipeline run.

## Decision
- The pipeline runs in one compute worker (`load_gene`). On completion it transfers the
  timeline bytes to the main thread, where `TimelineView` answers `state_at` synchronously.
- Messages carry a request id; the client drops replies from superseded runs.
- Cancellation goes through the `worker_bridge::CancelToken` trait: `AtomicCancel` natively, a
  SharedArrayBuffer `Int32Array` flag read with `Atomics.load` in the browser. Stages call
  `cancel.check()?` between chunks. Without cross-origin isolation the client terminates and
  respawns the worker instead.
- Progress goes through `ProgressSink`: `ChannelSink` (std mpsc) natively, a JS callback that
  `postMessage`s in the browser.

## Why not mpsc between UI and worker
The browser main thread may not block, and the two sides are separate JS realms. `postMessage`
already is an ordered async channel. mpsc stays where it fits: native progress reporting.

## Consequences
- Two WASM instances (worker and main thread) load the same module.
- Every long loop needs cancel checks; reviewers should look for them.
