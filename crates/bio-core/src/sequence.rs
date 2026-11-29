use serde::{Deserialize, Serialize};

use crate::{Alphabet, BioError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sequence {
    id: String,
    alphabet: Alphabet,
    residues: Vec<u8>,
}

impl Sequence {
    pub fn new(id: impl Into<String>, alphabet: Alphabet, raw: &[u8]) -> Result<Self, BioError> {
        let residues: Vec<u8> = raw.iter().map(u8::to_ascii_uppercase).collect();
        if let Some(position) = residues.iter().position(|&r| !alphabet.accepts(r)) {
            return Err(BioError::InvalidResidue {
                residue: residues[position] as char,
                position,
                alphabet,
            });
        }
        Ok(Self {
            id: id.into(),
            alphabet,
            residues,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn alphabet(&self) -> Alphabet {
        self.alphabet
    }

    pub fn residues(&self) -> &[u8] {
        &self.residues
    }

    pub fn len(&self) -> usize {
        self.residues.len()
    }

    pub fn is_empty(&self) -> bool {
        self.residues.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uppercases_and_validates() {
        let seq = Sequence::new("s1", Alphabet::Dna, b"acgt-").unwrap();
        assert_eq!(seq.residues(), b"ACGT-");
    }

    #[test]
    fn rejects_invalid_residue() {
        let err = Sequence::new("s1", Alphabet::Dna, b"ACXT").unwrap_err();
        assert!(matches!(err, BioError::InvalidResidue { position: 2, .. }));
    }
}
