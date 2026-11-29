use bio_core::BioError;
use mc_align::AlignError;
use mc_fetch::FetchError;
use mc_model::ModelError;
use mc_phylo::PhyloError;
use thiserror::Error;
use worker_bridge::Cancelled;

#[derive(Debug, Error, PartialEq)]
pub enum PipelineError {
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    Fetch(#[from] FetchError),
    #[error(transparent)]
    Sequence(#[from] BioError),
    #[error(transparent)]
    Model(#[from] ModelError),
    #[error(transparent)]
    Align(AlignError),
    #[error(transparent)]
    Phylo(PhyloError),
}

impl From<Cancelled> for PipelineError {
    fn from(_: Cancelled) -> Self {
        Self::Cancelled
    }
}

impl From<AlignError> for PipelineError {
    fn from(e: AlignError) -> Self {
        match e {
            AlignError::Cancelled => Self::Cancelled,
            other => Self::Align(other),
        }
    }
}

impl From<PhyloError> for PipelineError {
    fn from(e: PhyloError) -> Self {
        match e {
            PhyloError::Cancelled => Self::Cancelled,
            other => Self::Phylo(other),
        }
    }
}
