use mc_model::{Alignment, Tree};
use worker_bridge::CancelToken;

use crate::{PhyloError, SubstitutionModel};

/// Felsenstein pruning: per-node partial likelihoods, combined with `pi` at the root.
pub fn log_likelihood(
    _tree: &Tree,
    _alignment: &Alignment,
    _model: &impl SubstitutionModel,
) -> Result<f64, PhyloError> {
    todo!("milestone 2: pruning over site patterns")
}

/// Coordinate ascent over branch lengths until the log-likelihood gain drops below `tol`.
pub fn optimize_branches(
    _tree: &mut Tree,
    _alignment: &Alignment,
    _model: &impl SubstitutionModel,
    _tol: f64,
    _cancel: &impl CancelToken,
) -> Result<f64, PhyloError> {
    todo!("milestone 2: Brent per branch")
}
