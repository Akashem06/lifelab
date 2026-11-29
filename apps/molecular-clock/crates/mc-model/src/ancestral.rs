use serde::{Deserialize, Serialize};

use crate::NodeId;

/// Most likely state at one site of one internal node, with its posterior probability.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AncestralState {
    pub node: NodeId,
    pub site: u32,
    pub state: u8,
    pub probability: f32,
}
