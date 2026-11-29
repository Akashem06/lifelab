//! Transport-agnostic primitives for talking to a compute worker.
//!
//! Pipelines depend only on the traits here. Native code backs them with
//! `std::sync` types; `*-wasm` crates back them with a SharedArrayBuffer flag
//! and `postMessage`.

pub mod cancel;
pub mod envelope;
pub mod progress;

pub use cancel::{AtomicCancel, CancelToken, Cancelled, NeverCancel};
pub use envelope::{Envelope, RequestId};
pub use progress::{ChannelSink, NullSink, Progress, ProgressSink};
