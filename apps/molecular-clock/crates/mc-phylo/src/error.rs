use mc_model::ModelError;
use thiserror::Error;
use worker_bridge::Cancelled;

#[derive(Debug, Error, PartialEq)]
pub enum PhyloError {
    #[error("sequences too divergent for distance correction (p = {0})")]
    Saturated(f64),
    #[error("need at least three taxa, got {0}")]
    TooFewTaxa(usize),
    #[error("taxon {0:?} is missing from a tree or appears more than once")]
    TaxonMismatch(String),
    #[error(transparent)]
    Model(#[from] ModelError),
    #[error("cancelled")]
    Cancelled,
}

impl From<Cancelled> for PhyloError {
    fn from(_: Cancelled) -> Self {
        Self::Cancelled
    }
}
