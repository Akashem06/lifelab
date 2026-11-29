use serde::{Deserialize, Serialize};

use crate::NodeId;

/// A substitution on the branch above `node`, placed at `mya` million years ago.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MutationEvent {
    pub node: NodeId,
    pub site: u32,
    pub from: u8,
    pub to: u8,
    pub mya: f64,
}
