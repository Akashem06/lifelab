use bio_core::alphabet::GAP;

use crate::dp::{self, Gaps, Step};
use crate::{GapPenalty, Scoring};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairwiseAlignment {
    pub a: Vec<u8>,
    pub b: Vec<u8>,
    pub score: i32,
}

/// Global alignment with affine gaps (Gotoh): three DP grids, O(nm) time and memory.
pub fn global(a: &[u8], b: &[u8], scoring: &impl Scoring, gaps: GapPenalty) -> PairwiseAlignment {
    let sub = |i: usize, j: usize| f64::from(scoring.score(a[i], b[j]));
    let (score, steps) = dp::align(a.len(), b.len(), sub, gaps.into());
    let (mut ra, mut rb) = (
        Vec::with_capacity(steps.len()),
        Vec::with_capacity(steps.len()),
    );
    let (mut ia, mut ib) = (a.iter(), b.iter());
    for step in steps {
        let take_a = step != Step::OnlyB;
        let take_b = step != Step::OnlyA;
        ra.push(if take_a {
            *ia.next().unwrap_or(&GAP)
        } else {
            GAP
        });
        rb.push(if take_b {
            *ib.next().unwrap_or(&GAP)
        } else {
            GAP
        });
    }
    PairwiseAlignment {
        a: ra,
        b: rb,
        score: score.round() as i32,
    }
}

/// Scores two gapped rows directly, charging each gap run `open + (k - 1) * extend`.
pub fn score_rows(a: &[u8], b: &[u8], scoring: &impl Scoring, gaps: GapPenalty) -> i32 {
    let pairs: i32 = a
        .iter()
        .zip(b)
        .filter(|(&x, &y)| x != GAP && y != GAP)
        .map(|(&x, &y)| scoring.score(x, y))
        .sum();
    pairs - gap_cost(a, b, gaps) - gap_cost(b, a, gaps)
}

/// Cost of the gap runs in `row`, ignoring columns where both rows are gaps.
fn gap_cost(row: &[u8], other: &[u8], gaps: GapPenalty) -> i32 {
    let mut cost = 0;
    let mut run = 0;
    for (&x, &y) in row.iter().zip(other) {
        if x == GAP && y == GAP {
            continue;
        }
        if x == GAP {
            run += 1;
        } else {
            cost += gaps.cost(run);
            run = 0;
        }
    }
    cost + gaps.cost(run)
}

impl From<GapPenalty> for Gaps {
    fn from(g: GapPenalty) -> Self {
        Self {
            open: f64::from(g.open),
            extend: f64::from(g.extend),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::scoring::{Blosum62, MatchMismatch};

    const SIMPLE: MatchMismatch = MatchMismatch {
        matched: 1,
        mismatched: -1,
    };
    const LINEAR: GapPenalty = GapPenalty { open: 2, extend: 2 };
    const AFFINE: GapPenalty = GapPenalty { open: 3, extend: 1 };

    fn run(a: &str, b: &str, scoring: &impl Scoring, gaps: GapPenalty) -> (String, String, i32) {
        let aln = global(a.as_bytes(), b.as_bytes(), scoring, gaps);
        let text = |r: Vec<u8>| String::from_utf8(r).unwrap();
        (text(aln.a), text(aln.b), aln.score)
    }

    fn degap(row: &[u8]) -> Vec<u8> {
        row.iter().copied().filter(|&c| c != GAP).collect()
    }

    #[test]
    fn identical_sequences_have_no_gaps() {
        assert_eq!(
            run("ACDE", "ACDE", &SIMPLE, LINEAR),
            ("ACDE".into(), "ACDE".into(), 4)
        );
    }

    #[test]
    fn single_deletion() {
        assert_eq!(
            run("ACDE", "ADE", &SIMPLE, LINEAR),
            ("ACDE".into(), "A-DE".into(), 1)
        );
    }

    #[test]
    fn affine_prefers_one_long_gap() {
        // Two separate gaps would cost 2 * 3 = 6; one run of two costs 3 + 1 = 4.
        assert_eq!(
            run("AAKKAA", "AAAA", &SIMPLE, AFFINE),
            ("AAKKAA".into(), "AA--AA".into(), 0)
        );
    }

    #[test]
    fn empty_against_sequence_is_one_gap() {
        assert_eq!(
            run("", "ACD", &SIMPLE, AFFINE),
            ("---".into(), "ACD".into(), -5)
        );
        assert_eq!(run("", "", &SIMPLE, AFFINE), ("".into(), "".into(), 0));
    }

    #[test]
    fn blosum_aligns_similar_letters() {
        let (a, b, score) = run(
            "HEAGAWGHEE",
            "PAWHEAE",
            &Blosum62,
            GapPenalty::BLOSUM62_DEFAULT,
        );
        assert_eq!(degap(a.as_bytes()), b"HEAGAWGHEE");
        assert_eq!(degap(b.as_bytes()), b"PAWHEAE");
        let rescored = score_rows(
            a.as_bytes(),
            b.as_bytes(),
            &Blosum62,
            GapPenalty::BLOSUM62_DEFAULT,
        );
        assert_eq!(score, rescored);
    }

    fn protein() -> impl Strategy<Value = Vec<u8>> {
        prop::collection::vec(
            prop::sample::select(b"ACDEFGHIKLMNPQRSTVWY".to_vec()),
            0..40,
        )
    }

    proptest! {
        #[test]
        fn rows_degap_to_inputs(a in protein(), b in protein()) {
            let aln = global(&a, &b, &Blosum62, GapPenalty::BLOSUM62_DEFAULT);
            prop_assert_eq!(aln.a.len(), aln.b.len());
            prop_assert_eq!(degap(&aln.a), a);
            prop_assert_eq!(degap(&aln.b), b);
        }

        #[test]
        fn reported_score_matches_rescoring(a in protein(), b in protein()) {
            let gaps = GapPenalty::BLOSUM62_DEFAULT;
            let aln = global(&a, &b, &Blosum62, gaps);
            prop_assert!(aln.a.iter().zip(&aln.b).all(|(&x, &y)| x != GAP || y != GAP));
            prop_assert_eq!(aln.score, score_rows(&aln.a, &aln.b, &Blosum62, gaps));
        }

        #[test]
        fn score_is_symmetric(a in protein(), b in protein()) {
            let gaps = GapPenalty::BLOSUM62_DEFAULT;
            prop_assert_eq!(
                global(&a, &b, &Blosum62, gaps).score,
                global(&b, &a, &Blosum62, gaps).score
            );
        }
    }
}
