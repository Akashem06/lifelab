//! Messages between the UI and the compute worker.
//!
//! Cancellation is not a message: a busy worker cannot read its inbox, so it
//! polls a shared flag instead (see ADR 0006).

use serde::{Deserialize, Serialize};
use worker_bridge::Progress;

use crate::{GeneSymbol, MutationEvent, NodeId, SpeciesSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Command {
    LoadGene {
        symbol: GeneSymbol,
        species_set: SpeciesSet,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Event {
    Progress(Progress),
    /// The timeline is sent separately as a transferable byte buffer.
    Ready {
        summary: GeneSummary,
    },
    Failed {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneSummary {
    pub symbol: GeneSymbol,
    pub species: u32,
    pub sites: u32,
    pub oldest_mya: f64,
}

/// What the panes render for one slider position. Produced on the main thread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub mya: f64,
    pub lineages: Vec<Lineage>,
    pub events: Vec<MutationEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lineage {
    pub node: NodeId,
    pub residues: Vec<u8>,
    pub confidence: Vec<f32>,
}
