use thiserror::Error;
use worker_bridge::Cancelled;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AlignError {
    #[error("need at least two sequences, got {0}")]
    TooFewSequences(usize),
    #[error("CDS for {id} does not translate to its protein")]
    CdsMismatch { id: String },
    #[error("cancelled")]
    Cancelled,
}

impl From<Cancelled> for AlignError {
    fn from(_: Cancelled) -> Self {
        Self::Cancelled
    }
}
