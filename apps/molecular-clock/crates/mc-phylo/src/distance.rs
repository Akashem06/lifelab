use mc_model::Alignment;
use numerics::Matrix;

use crate::PhyloError;

const GAP: u8 = b'-';

/// Symmetric matrix of corrected pairwise distances between alignment rows.
pub fn matrix(alignment: &Alignment, states: usize) -> Result<Matrix, PhyloError> {
    let rows = alignment.rows();
    let mut d = Matrix::zeros(rows.len());
    for i in 0..rows.len() {
        for j in i + 1..rows.len() {
            let p = p_distance(rows[i].residues(), rows[j].residues());
            let dist = jukes_cantor(p, states)?;
            d[(i, j)] = dist;
            d[(j, i)] = dist;
        }
    }
    Ok(d)
}

/// Fraction of differing sites, ignoring columns where either row has a gap.
pub fn p_distance(a: &[u8], b: &[u8]) -> f64 {
    let (compared, differing) = a
        .iter()
        .zip(b)
        .filter(|(&x, &y)| x != GAP && y != GAP)
        .fold((0u32, 0u32), |(n, d), (x, y)| {
            (n + 1, d + u32::from(x != y))
        });
    if compared == 0 {
        0.0
    } else {
        f64::from(differing) / f64::from(compared)
    }
}

/// Jukes-Cantor correction generalized to `states` letters (4 for DNA, 20 for protein).
pub fn jukes_cantor(p: f64, states: usize) -> Result<f64, PhyloError> {
    if p <= 0.0 {
        return Ok(0.0);
    }
    let b = 1.0 - 1.0 / states as f64;
    let inner = 1.0 - p / b;
    if inner <= 0.0 {
        return Err(PhyloError::Saturated(p));
    }
    Ok(-b * inner.ln())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn ignores_gap_columns() {
        assert_eq!(p_distance(b"AC-T", b"AGGT"), 1.0 / 3.0);
    }

    #[test]
    fn matches_dna_formula() {
        let p: f64 = 0.2;
        let expected = -0.75 * (1.0 - 4.0 / 3.0 * p).ln();
        assert!((jukes_cantor(p, 4).unwrap() - expected).abs() < 1e-12);
    }

    #[test]
    fn identical_is_positive_zero() {
        assert!(jukes_cantor(0.0, 20).unwrap().is_sign_positive());
    }

    #[test]
    fn saturates() {
        assert!(matches!(
            jukes_cantor(0.75, 4),
            Err(PhyloError::Saturated(_))
        ));
    }

    proptest! {
        #[test]
        fn correction_never_shrinks_distance(p in 0.0f64..0.74) {
            prop_assert!(jukes_cantor(p, 4).unwrap() >= p);
        }
    }
}
