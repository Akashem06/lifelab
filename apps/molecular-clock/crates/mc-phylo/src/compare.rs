use std::collections::{HashMap, HashSet};

use mc_model::Tree;

use crate::PhyloError;

type Split = Vec<u64>;

/// Robinson-Foulds distance between unrooted topologies, restricted to `taxa`.
/// Leaves with other labels are ignored, so a large reference tree can be compared
/// on the taxa both trees share. 0 means the same branching pattern.
pub fn robinson_foulds(a: &Tree, b: &Tree, taxa: &[&str]) -> Result<usize, PhyloError> {
    let (sa, sb) = (splits(a, taxa)?, splits(b, taxa)?);
    Ok(sa.symmetric_difference(&sb).count())
}

/// Nontrivial bipartitions of `taxa` induced by `tree`, each stored as the side
/// without taxon 0.
pub fn splits(tree: &Tree, taxa: &[&str]) -> Result<HashSet<Split>, PhyloError> {
    let n = taxa.len();
    let index: HashMap<&str, usize> = taxa.iter().enumerate().map(|(i, &t)| (t, i)).collect();
    let words = n.div_ceil(64);
    let mut below: Vec<Split> = vec![vec![0; words]; tree.len()];
    let mut seen = vec![false; n];

    for id in tree.postorder() {
        let node = tree.node(id);
        let mut bits = vec![0u64; words];
        if let Some(&i) = node
            .label
            .as_deref()
            .and_then(|l| index.get(l))
            .filter(|_| node.children.is_empty())
        {
            if std::mem::replace(&mut seen[i], true) {
                return Err(PhyloError::TaxonMismatch(taxa[i].to_owned()));
            }
            bits[i / 64] |= 1 << (i % 64);
        }
        for child in &node.children {
            let child_bits = &below[child.0 as usize];
            bits.iter_mut().zip(child_bits).for_each(|(w, c)| *w |= c);
        }
        below[id.0 as usize] = bits;
    }
    if let Some(i) = seen.iter().position(|s| !s) {
        return Err(PhyloError::TaxonMismatch(taxa[i].to_owned()));
    }

    Ok(below
        .into_iter()
        .map(|bits| canonical(bits, n))
        .filter(|bits| (2..=n.saturating_sub(2)).contains(&count(bits)))
        .collect())
}

fn canonical(mut bits: Split, n: usize) -> Split {
    if bits.first().is_some_and(|w| w & 1 == 1) {
        for (k, w) in bits.iter_mut().enumerate() {
            let valid = n.saturating_sub(64 * k).min(64);
            let mask = if valid == 64 {
                u64::MAX
            } else {
                (1u64 << valid) - 1
            };
            *w = !*w & mask;
        }
    }
    bits
}

fn count(bits: &Split) -> usize {
    bits.iter().map(|w| w.count_ones() as usize).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIVE: [&str; 5] = ["a", "b", "c", "d", "e"];

    fn rf(x: &str, y: &str, taxa: &[&str]) -> Result<usize, PhyloError> {
        robinson_foulds(
            &Tree::from_newick(x).unwrap(),
            &Tree::from_newick(y).unwrap(),
            taxa,
        )
    }

    #[test]
    fn same_topology_is_zero_regardless_of_root_and_order() {
        assert_eq!(rf("((a,b),(c,(d,e)));", "(e,d,(c,(b,a)));", &FIVE), Ok(0));
    }

    #[test]
    fn one_swap_costs_two() {
        assert_eq!(rf("((a,b),(c,(d,e)));", "((a,c),(b,(d,e)));", &FIVE), Ok(2));
    }

    #[test]
    fn maximum_is_twice_n_minus_three() {
        let six = ["a", "b", "c", "d", "e", "f"];
        assert_eq!(
            rf("((a,b),(c,d),(e,f));", "((a,c),(b,e),(d,f));", &six),
            Ok(6)
        );
    }

    #[test]
    fn ignores_leaves_outside_taxa() {
        assert_eq!(
            rf("((a,(b,x)),(c,(d,(e,y))));", "((a,b),(c,(d,e)));", &FIVE),
            Ok(0)
        );
    }

    #[test]
    fn missing_or_repeated_taxon_is_an_error() {
        assert_eq!(
            rf("((a,b),(c,d));", "((a,b),(c,(d,e)));", &FIVE),
            Err(PhyloError::TaxonMismatch("e".into()))
        );
        assert_eq!(
            rf("((a,b),(c,(d,e)),a);", "((a,b),(c,(d,e)));", &FIVE),
            Err(PhyloError::TaxonMismatch("a".into()))
        );
    }
}
