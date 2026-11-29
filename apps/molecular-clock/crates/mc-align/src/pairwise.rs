use crate::{GapPenalty, Scoring};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairwiseAlignment {
    pub a: Vec<u8>,
    pub b: Vec<u8>,
    pub score: i32,
}

/// Global alignment with affine gaps (Gotoh): three DP grids, O(nm) time and memory.
pub fn global(
    _a: &[u8],
    _b: &[u8],
    _scoring: &impl Scoring,
    _gaps: GapPenalty,
) -> PairwiseAlignment {
    todo!("milestone 1: match / gap-in-a / gap-in-b grids plus traceback")
}
