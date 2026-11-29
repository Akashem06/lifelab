use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BioError {
    #[error("invalid residue {residue:?} at position {position} for {alphabet:?}")]
    InvalidResidue {
        residue: char,
        position: usize,
        alphabet: crate::Alphabet,
    },
    #[error("FASTA record at line {line} has no header")]
    MissingHeader { line: usize },
    #[error("codon {0:?} is not three valid nucleotides")]
    InvalidCodon(String),
}
