use bio_core::alphabet::GAP;

use crate::dp::{self, Step};
use crate::pairwise::score_rows;
use crate::{GapPenalty, Scoring};

/// Aligned rows plus which input sequence each row came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Profile {
    pub members: Vec<usize>,
    pub rows: Vec<Vec<u8>>,
}

impl Profile {
    pub fn single(member: usize, residues: &[u8]) -> Self {
        Self {
            members: vec![member],
            rows: vec![residues.to_vec()],
        }
    }

    pub fn width(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }

    /// Letters in column `c` with their share of the rows. Gaps are left out, so a
    /// column that is half gaps scores half as strongly.
    fn column(&self, c: usize) -> Vec<(u8, f64)> {
        let share = 1.0 / self.rows.len() as f64;
        let mut out: Vec<(u8, f64)> = Vec::new();
        for row in &self.rows {
            let r = row[c];
            if r == GAP {
                continue;
            }
            match out.iter_mut().find(|(x, _)| *x == r) {
                Some((_, w)) => *w += share,
                None => out.push((r, share)),
            }
        }
        out
    }

    /// Removes row `k`, dropping columns left with only gaps.
    pub fn without(&self, k: usize) -> (Self, Profile) {
        let mut rest = self.clone();
        let row = rest.rows.remove(k);
        let member = rest.members.remove(k);
        let keep: Vec<bool> = (0..rest.width())
            .map(|c| rest.rows.iter().any(|r| r[c] != GAP))
            .collect();
        for r in &mut rest.rows {
            *r = r
                .iter()
                .zip(&keep)
                .filter(|(_, &k)| k)
                .map(|(&b, _)| b)
                .collect();
        }
        let residues: Vec<u8> = row.into_iter().filter(|&b| b != GAP).collect();
        (rest, Profile::single(member, &residues))
    }
}

/// Aligns two profiles column against column with the expected BLOSUM score
/// over all letter pairs, then splices gaps into every row.
pub(crate) fn align(a: &Profile, b: &Profile, scoring: &impl Scoring, gaps: GapPenalty) -> Profile {
    let ca: Vec<_> = (0..a.width()).map(|c| a.column(c)).collect();
    let cb: Vec<_> = (0..b.width()).map(|c| b.column(c)).collect();
    let sub = |i: usize, j: usize| {
        ca[i]
            .iter()
            .flat_map(|&(x, wx)| cb[j].iter().map(move |&(y, wy)| (x, y, wx * wy)))
            .map(|(x, y, w)| w * f64::from(scoring.score(x, y)))
            .sum()
    };
    let (_, steps) = dp::align(ca.len(), cb.len(), sub, gaps.into());
    let mut out = Profile {
        members: a.members.iter().chain(&b.members).copied().collect(),
        rows: vec![Vec::with_capacity(steps.len()); a.rows.len() + b.rows.len()],
    };
    let (mut i, mut j) = (0, 0);
    for step in steps {
        let (take_a, take_b) = (step != Step::OnlyB, step != Step::OnlyA);
        let (rows_a, rows_b) = out.rows.split_at_mut(a.rows.len());
        for (dst, src) in rows_a.iter_mut().zip(&a.rows) {
            dst.push(if take_a { src[i] } else { GAP });
        }
        for (dst, src) in rows_b.iter_mut().zip(&b.rows) {
            dst.push(if take_b { src[j] } else { GAP });
        }
        i += usize::from(take_a);
        j += usize::from(take_b);
    }
    out
}

/// Sum over all row pairs of their pairwise score with affine gaps.
pub(crate) fn sum_of_pairs(p: &Profile, scoring: &impl Scoring, gaps: GapPenalty) -> i64 {
    let rows = &p.rows;
    (0..rows.len())
        .flat_map(|i| (i + 1..rows.len()).map(move |j| (i, j)))
        .map(|(i, j)| i64::from(score_rows(&rows[i], &rows[j], scoring, gaps)))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scoring::Blosum62;

    const GAPS: GapPenalty = GapPenalty::BLOSUM62_DEFAULT;

    fn text(p: &Profile) -> Vec<String> {
        p.rows
            .iter()
            .map(|r| String::from_utf8(r.clone()).unwrap())
            .collect()
    }

    #[test]
    fn single_profiles_match_pairwise() {
        let (a, b) = (b"HEAGAWGHEE".as_slice(), b"PAWHEAE".as_slice());
        let merged = align(
            &Profile::single(0, a),
            &Profile::single(1, b),
            &Blosum62,
            GAPS,
        );
        let pair = crate::pairwise::global(a, b, &Blosum62, GAPS);
        assert_eq!(merged.rows, vec![pair.a, pair.b]);
        assert_eq!(merged.members, vec![0, 1]);
    }

    #[test]
    fn gaps_spread_to_every_row_of_a_profile() {
        let ab = align(
            &Profile::single(0, b"MKVL"),
            &Profile::single(1, b"MKVL"),
            &Blosum62,
            GAPS,
        );
        let merged = align(&ab, &Profile::single(2, b"MKWVL"), &Blosum62, GAPS);
        assert_eq!(text(&merged), ["MK-VL", "MK-VL", "MKWVL"]);
    }

    #[test]
    fn without_drops_emptied_columns() {
        let p = Profile {
            members: vec![0, 1, 2],
            rows: vec![b"MK-VL".to_vec(), b"MK-VL".to_vec(), b"MKWVL".to_vec()],
        };
        let (rest, one) = p.without(2);
        assert_eq!(text(&rest), ["MKVL", "MKVL"]);
        assert_eq!(one.rows, vec![b"MKWVL".to_vec()]);
        assert_eq!(one.members, vec![2]);
    }
}
