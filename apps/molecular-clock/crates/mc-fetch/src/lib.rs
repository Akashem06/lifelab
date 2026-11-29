//! Data access behind one trait. Transport (browser fetch, native HTTP) is
//! supplied by the caller; this crate owns routes, decoding and retry rules.

pub mod decode;
pub mod error;
pub mod mock;
pub mod retry;
pub mod routes;
pub mod source;

pub use error::FetchError;
pub use mock::MockSource;
pub use retry::RetryPolicy;
pub use source::DataSource;
