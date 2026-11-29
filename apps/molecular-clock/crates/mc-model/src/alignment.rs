use bio_core::Sequence;
use serde::{Deserialize, Serialize};

use crate::ModelError;

/// Rows of equal length; row `i` belongs to leaf `i` of the tree it is paired with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alignment {
    rows: Vec<Sequence>,
}

impl Alignment {
    pub fn new(rows: Vec<Sequence>) -> Result<Self, ModelError> {
        let expected = rows.first().ok_or(ModelError::EmptyAlignment)?.len();
        if let Some((row, seq)) = rows.iter().enumerate().find(|(_, s)| s.len() != expected) {
            return Err(ModelError::RaggedAlignment {
                expected,
                row,
                found: seq.len(),
            });
        }
        Ok(Self { rows })
    }

    pub fn rows(&self) -> &[Sequence] {
        &self.rows
    }

    pub fn width(&self) -> usize {
        self.rows[0].len()
    }

    pub fn column(&self, site: usize) -> impl Iterator<Item = u8> + '_ {
        self.rows.iter().map(move |row| row.residues()[site])
    }
}

#[cfg(test)]
mod tests {
    use bio_core::Alphabet;

    use super::*;

    fn seq(id: &str, s: &[u8]) -> Sequence {
        Sequence::new(id, Alphabet::Dna, s).unwrap()
    }

    #[test]
    fn reads_columns() {
        let aln = Alignment::new(vec![seq("a", b"AC"), seq("b", b"AG")]).unwrap();
        assert_eq!(aln.column(1).collect::<Vec<_>>(), b"CG");
    }

    #[test]
    fn rejects_ragged_rows() {
        let err = Alignment::new(vec![seq("a", b"AC"), seq("b", b"A")]).unwrap_err();
        assert!(matches!(err, ModelError::RaggedAlignment { row: 1, .. }));
    }
}
