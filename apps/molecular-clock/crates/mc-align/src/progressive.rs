use bio_core::Sequence;
use mc_model::Alignment;
use worker_bridge::{CancelToken, ProgressSink};

use crate::{AlignError, GapPenalty, Scoring};

/// Pairwise distances, guide tree, profile merges along the tree, then refinement.
pub fn align(
    _sequences: &[Sequence],
    _scoring: &impl Scoring,
    _gaps: GapPenalty,
    _progress: &impl ProgressSink,
    _cancel: &impl CancelToken,
) -> Result<Alignment, AlignError> {
    todo!("milestone 1: progressive MSA")
}
