//! Posterior state probabilities at internal nodes. Never picks colors or display.

use mc_model::{Alignment, AncestralState, Tree};
use mc_phylo::{PhyloError, SubstitutionModel};
use worker_bridge::CancelToken;

/// `P(x | data) ~ L_down(x) * L_up(x)` per internal node and site; keeps the argmax.
pub fn marginal(
    _tree: &Tree,
    _alignment: &Alignment,
    _model: &impl SubstitutionModel,
    _cancel: &impl CancelToken,
) -> Result<Vec<AncestralState>, PhyloError> {
    todo!("milestone 2: down-pass, up-pass, normalize")
}
