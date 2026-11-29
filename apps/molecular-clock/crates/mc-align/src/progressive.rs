use bio_core::{alphabet::GAP, Sequence};
use mc_model::Alignment;
use worker_bridge::{CancelToken, Progress, ProgressSink};

use crate::profile::{self, Profile};
use crate::{guide, pairwise, AlignError, GapPenalty, Scoring};

const REFINE_ROUNDS: usize = 2;

/// Pairwise distances, guide tree, profile merges along the tree, then refinement.
pub fn align(
    sequences: &[Sequence],
    scoring: &impl Scoring,
    gaps: GapPenalty,
    progress: &impl ProgressSink,
    cancel: &impl CancelToken,
) -> Result<Alignment, AlignError> {
    if sequences.len() < 2 {
        return Err(AlignError::TooFewSequences(sequences.len()));
    }
    let report = |fraction: f32| {
        progress.report(Progress {
            stage: "align".into(),
            fraction,
        })
    };
    let distances = distances(sequences, scoring, gaps, cancel)?;
    report(0.4);
    let merged = merge_along_guide(sequences, &distances, scoring, gaps, cancel)?;
    report(0.7);
    let refined = refine(merged, scoring, gaps, cancel)?;
    report(1.0);
    to_alignment(refined, sequences)
}

/// `1 - identity` over the columns of each pairwise alignment where neither row has a gap.
fn distances(
    sequences: &[Sequence],
    scoring: &impl Scoring,
    gaps: GapPenalty,
    cancel: &impl CancelToken,
) -> Result<Vec<Vec<f64>>, AlignError> {
    let n = sequences.len();
    let mut d = vec![vec![0.0; n]; n];
    for i in 0..n {
        cancel.check()?;
        for j in i + 1..n {
            let pair = pairwise::global(
                sequences[i].residues(),
                sequences[j].residues(),
                scoring,
                gaps,
            );
            let dist = 1.0 - identity(&pair.a, &pair.b);
            d[i][j] = dist;
            d[j][i] = dist;
        }
    }
    Ok(d)
}

fn identity(a: &[u8], b: &[u8]) -> f64 {
    let (same, compared) = a
        .iter()
        .zip(b)
        .filter(|(&x, &y)| x != GAP && y != GAP)
        .fold((0u32, 0u32), |(s, c), (x, y)| {
            (s + u32::from(x == y), c + 1)
        });
    if compared == 0 {
        0.0
    } else {
        f64::from(same) / f64::from(compared)
    }
}

fn merge_along_guide(
    sequences: &[Sequence],
    distances: &[Vec<f64>],
    scoring: &impl Scoring,
    gaps: GapPenalty,
    cancel: &impl CancelToken,
) -> Result<Profile, AlignError> {
    let mut clusters: Vec<Option<Profile>> = sequences
        .iter()
        .enumerate()
        .map(|(i, s)| Some(Profile::single(i, s.residues())))
        .collect();
    for (x, y) in guide::upgma(distances) {
        cancel.check()?;
        let (a, b) = (clusters[x].take(), clusters[y].take());
        let merged = a.zip(b).map(|(a, b)| profile::align(&a, &b, scoring, gaps));
        clusters.push(merged);
    }
    clusters
        .pop()
        .flatten()
        .ok_or(AlignError::TooFewSequences(sequences.len()))
}

/// Realigns each row against the rest and keeps the change when sum-of-pairs improves.
fn refine(
    mut best: Profile,
    scoring: &impl Scoring,
    gaps: GapPenalty,
    cancel: &impl CancelToken,
) -> Result<Profile, AlignError> {
    let mut best_score = profile::sum_of_pairs(&best, scoring, gaps);
    for _ in 0..REFINE_ROUNDS {
        let mut improved = false;
        for k in 0..best.rows.len() {
            cancel.check()?;
            let (rest, one) = best.without(k);
            let candidate = profile::align(&rest, &one, scoring, gaps);
            let score = profile::sum_of_pairs(&candidate, scoring, gaps);
            if score > best_score {
                (best, best_score, improved) = (candidate, score, true);
            }
        }
        if !improved {
            break;
        }
    }
    Ok(best)
}

fn to_alignment(profile: Profile, sequences: &[Sequence]) -> Result<Alignment, AlignError> {
    let mut rows: Vec<(usize, Vec<u8>)> = profile.members.into_iter().zip(profile.rows).collect();
    rows.sort_by_key(|(m, _)| *m);
    let rows = rows
        .into_iter()
        .map(|(m, row)| {
            let s = &sequences[m];
            Sequence::new(s.id(), s.alphabet(), &row)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Alignment::new(rows)?)
}

#[cfg(test)]
mod tests {
    use bio_core::Alphabet;
    use proptest::prelude::*;
    use worker_bridge::{AtomicCancel, NeverCancel, NullSink};

    use super::*;
    use crate::scoring::Blosum62;

    const GAPS: GapPenalty = GapPenalty::BLOSUM62_DEFAULT;

    fn seqs(items: &[(&str, &[u8])]) -> Vec<Sequence> {
        items
            .iter()
            .map(|(id, s)| Sequence::new(*id, Alphabet::Protein, s).unwrap())
            .collect()
    }

    fn run(input: &[Sequence]) -> Alignment {
        align(input, &Blosum62, GAPS, &NullSink, &NeverCancel).unwrap()
    }

    fn rows(aln: &Alignment) -> Vec<String> {
        aln.rows()
            .iter()
            .map(|r| String::from_utf8(r.residues().to_vec()).unwrap())
            .collect()
    }

    #[test]
    fn identical_inputs_need_no_gaps() {
        let input = seqs(&[
            ("a", b"MVHLTPEEK"),
            ("b", b"MVHLTPEEK"),
            ("c", b"MVHLTPEEK"),
        ]);
        assert_eq!(rows(&run(&input)), ["MVHLTPEEK"; 3]);
    }

    #[test]
    fn keeps_input_order_and_ids() {
        let input = seqs(&[("z", b"MKWVL"), ("a", b"MKVL"), ("m", b"MKVL")]);
        let aln = run(&input);
        let ids: Vec<_> = aln.rows().iter().map(Sequence::id).collect();
        assert_eq!(ids, ["z", "a", "m"]);
        assert_eq!(rows(&aln), ["MKWVL", "MK-VL", "MK-VL"]);
    }

    #[test]
    fn aligns_globin_fragments_with_an_indel() {
        let input = seqs(&[
            ("human", b"MVHLTPEEKSAVTALWGKV"),
            ("mouse", b"MVHLTDAEKAAVSCLWGKV"),
            ("chicken", b"MVHWTAEEKQLITGLWGKV"),
            ("frog", b"MVHLTAEEKSAVTGLWGKVNV"),
        ]);
        let aln = run(&input);
        assert_eq!(aln.width(), 21);
        let rows = rows(&aln);
        assert!(rows[..3]
            .iter()
            .all(|r| r.matches("--").count() == 1 && r.matches('-').count() == 2));
        assert_eq!(rows[3], "MVHLTAEEKSAVTGLWGKVNV");
        assert_eq!(&rows[0][..17], "MVHLTPEEKSAVTALWG");
    }

    #[test]
    fn rejects_a_single_sequence() {
        let err = align(
            &seqs(&[("a", b"MK")]),
            &Blosum62,
            GAPS,
            &NullSink,
            &NeverCancel,
        );
        assert_eq!(err, Err(AlignError::TooFewSequences(1)));
    }

    #[test]
    fn stops_when_cancelled() {
        let cancel = AtomicCancel::default();
        cancel.cancel();
        let input = seqs(&[("a", b"MK"), ("b", b"MK")]);
        assert_eq!(
            align(&input, &Blosum62, GAPS, &NullSink, &cancel),
            Err(AlignError::Cancelled)
        );
    }

    fn family() -> impl Strategy<Value = Vec<Vec<u8>>> {
        let letter = prop::sample::select(b"ACDEFGHIKLMNPQRSTVWY".to_vec());
        prop::collection::vec(prop::collection::vec(letter, 1..25), 2..6)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn rows_degap_to_inputs(family in family()) {
            let input: Vec<Sequence> = family
                .iter()
                .enumerate()
                .map(|(i, s)| Sequence::new(i.to_string(), Alphabet::Protein, s).unwrap())
                .collect();
            let aln = run(&input);
            for (row, original) in aln.rows().iter().zip(&family) {
                let degapped: Vec<u8> = row.residues().iter().copied().filter(|&c| c != GAP).collect();
                prop_assert_eq!(&degapped, original);
            }
            for site in 0..aln.width() {
                prop_assert!(aln.column(site).any(|c| c != GAP));
            }
        }
    }
}
