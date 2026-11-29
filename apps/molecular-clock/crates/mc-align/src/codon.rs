use bio_core::Sequence;
use mc_model::Alignment;

use crate::AlignError;

/// Places each codon under its aligned amino acid, so DNA gaps come in multiples of 3.
pub fn thread(_protein: &Alignment, _cds: &[Sequence]) -> Result<Alignment, AlignError> {
    todo!("milestone 2: codon threading")
}
