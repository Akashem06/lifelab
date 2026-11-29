//! Sequence alignment. Pure computation: no I/O, no UI.

pub mod codon;
pub mod error;
pub mod pairwise;
pub mod progressive;
pub mod scoring;

pub use error::AlignError;
pub use scoring::{GapPenalty, Scoring};
