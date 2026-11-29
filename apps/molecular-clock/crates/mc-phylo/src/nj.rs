use mc_model::Tree;
use numerics::Matrix;

use crate::PhyloError;

/// Saitou-Nei neighbor-joining, O(n^3). Leaf `i` is labeled `labels[i]`.
pub fn neighbor_joining(_distances: &Matrix, _labels: &[String]) -> Result<Tree, PhyloError> {
    todo!("milestone 1: join argmin Q(i, j), reduce matrix, repeat")
}
