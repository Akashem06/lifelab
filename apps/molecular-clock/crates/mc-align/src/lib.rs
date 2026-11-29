//! Sequence alignment. Pure computation: no I/O, no UI.

pub mod codon;
mod dp;
pub mod error;
mod guide;
pub mod pairwise;
mod profile;
pub mod progressive;
pub mod scoring;

pub use error::AlignError;
pub use scoring::{GapPenalty, Scoring};
