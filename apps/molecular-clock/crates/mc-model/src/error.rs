use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ModelError {
    #[error("alignment rows differ in length: expected {expected}, row {row} has {found}")]
    RaggedAlignment {
        expected: usize,
        row: usize,
        found: usize,
    },
    #[error("alignment has no rows")]
    EmptyAlignment,
    #[error("node {0} is already attached to a parent")]
    NodeAlreadyAttached(u32),
    #[error("tree is empty")]
    EmptyTree,
    #[error("gene symbol {0:?} is not valid")]
    InvalidGeneSymbol(String),
    #[error("invalid Newick at byte {position}: {reason}")]
    InvalidNewick {
        position: usize,
        reason: &'static str,
    },
}
