//! Domain types only. No computation beyond enforcing invariants.

pub mod alignment;
pub mod ancestral;
pub mod error;
pub mod events;
pub mod newick;
pub mod protocol;
pub mod species;
pub mod tree;
pub mod wire;

pub use alignment::Alignment;
pub use ancestral::AncestralState;
pub use error::ModelError;
pub use events::MutationEvent;
pub use species::{GeneSymbol, SpeciesSet};
pub use tree::{Node, NodeId, Tree};
