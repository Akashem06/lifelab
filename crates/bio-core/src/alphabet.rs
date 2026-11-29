use serde::{Deserialize, Serialize};

pub const GAP: u8 = b'-';

const NUCLEOTIDES: &[u8] = b"ACGTN";
const AMINO_ACIDS: &[u8] = b"ACDEFGHIKLMNPQRSTVWYX*";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Alphabet {
    Dna,
    Protein,
}

impl Alphabet {
    /// Number of model states (excludes ambiguity codes, gaps and stops).
    pub const fn states(self) -> usize {
        match self {
            Self::Dna => 4,
            Self::Protein => 20,
        }
    }

    pub fn accepts(self, residue: u8) -> bool {
        let residue = residue.to_ascii_uppercase();
        residue == GAP
            || match self {
                Self::Dna => NUCLEOTIDES.contains(&residue),
                Self::Protein => AMINO_ACIDS.contains(&residue),
            }
    }
}
