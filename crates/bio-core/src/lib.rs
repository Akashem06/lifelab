//! Biological sequence primitives shared by every app.

pub mod alphabet;
pub mod codon;
pub mod error;
pub mod fasta;
pub mod sequence;

pub use alphabet::Alphabet;
pub use error::BioError;
pub use sequence::Sequence;
