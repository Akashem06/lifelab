use mc_model::{NodeId, Tree};
use numerics::Matrix;

use crate::PhyloError;

/// Saitou-Nei neighbor-joining, O(n^3). Leaf `i` is labeled `labels[i]`.
/// Negative branch estimates are clamped to zero. The last three nodes join at the root.
pub fn neighbor_joining(distances: &Matrix, labels: &[String]) -> Result<Tree, PhyloError> {
    let n = labels.len();
    if n < 3 || distances.dim() != n {
        return Err(PhyloError::TooFewTaxa(n));
    }
    let mut tree = Tree::default();
    let mut nodes: Vec<NodeId> = labels.iter().map(|l| tree.add_leaf(l.as_str())).collect();
    let mut d: Vec<Vec<f64>> = (0..n).map(|i| distances.row(i).to_vec()).collect();

    while nodes.len() > 3 {
        let (i, j) = closest_pair(&d);
        let (li, lj) = branch_lengths(&d, i, j);
        let parent = tree.join(&[(nodes[i], li.max(0.0)), (nodes[j], lj.max(0.0))])?;
        merge(&mut d, &mut nodes, i, j, parent);
    }

    let half = |a: usize, b: usize, c: usize| ((d[a][b] + d[a][c] - d[b][c]) / 2.0).max(0.0);
    tree.join(&[
        (nodes[0], half(0, 1, 2)),
        (nodes[1], half(1, 0, 2)),
        (nodes[2], half(2, 0, 1)),
    ])?;
    Ok(tree)
}

fn row_sums(d: &[Vec<f64>]) -> Vec<f64> {
    d.iter().map(|row| row.iter().sum()).collect()
}

/// Pair minimizing `Q(i, j) = (n - 2) d(i, j) - S_i - S_j`; the first pair wins ties.
fn closest_pair(d: &[Vec<f64>]) -> (usize, usize) {
    let n = d.len();
    let s = row_sums(d);
    let q = |i: usize, j: usize| (n as f64 - 2.0) * d[i][j] - s[i] - s[j];
    let mut best = (0, 1);
    for i in 0..n {
        for j in i + 1..n {
            if q(i, j) < q(best.0, best.1) {
                best = (i, j);
            }
        }
    }
    best
}

fn branch_lengths(d: &[Vec<f64>], i: usize, j: usize) -> (f64, f64) {
    let s = row_sums(d);
    let li = d[i][j] / 2.0 + (s[i] - s[j]) / (2.0 * (d.len() as f64 - 2.0));
    (li, d[i][j] - li)
}

/// Replaces rows `i` and `j` (i < j) with one row for their new parent, appended last.
fn merge(d: &mut Vec<Vec<f64>>, nodes: &mut Vec<NodeId>, i: usize, j: usize, parent: NodeId) {
    let to_parent: Vec<f64> = (0..d.len())
        .filter(|&k| k != i && k != j)
        .map(|k| (d[i][k] + d[j][k] - d[i][j]) / 2.0)
        .collect();
    for idx in [j, i] {
        d.remove(idx);
        d.iter_mut().for_each(|row| {
            row.remove(idx);
        });
        nodes.remove(idx);
    }
    for (row, &v) in d.iter_mut().zip(&to_parent) {
        row.push(v);
    }
    d.push(to_parent.into_iter().chain([0.0]).collect());
    nodes.push(parent);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(rows: &[&[f64]]) -> Matrix {
        let mut m = Matrix::zeros(rows.len());
        for (i, row) in rows.iter().enumerate() {
            for (j, &v) in row.iter().enumerate() {
                m[(i, j)] = v;
            }
        }
        m
    }

    fn labels(names: &str) -> Vec<String> {
        names.split(' ').map(String::from).collect()
    }

    fn leaf_length(tree: &Tree, label: &str) -> f64 {
        tree.ids()
            .map(|id| tree.node(id))
            .find(|n| n.label.as_deref() == Some(label))
            .map(|n| n.branch_length)
            .unwrap()
    }

    /// The five-taxon example from Saitou and Nei, as worked on Wikipedia.
    #[test]
    fn recovers_textbook_tree() {
        let d = matrix(&[
            &[0.0, 5.0, 9.0, 9.0, 8.0],
            &[5.0, 0.0, 10.0, 10.0, 9.0],
            &[9.0, 10.0, 0.0, 8.0, 7.0],
            &[9.0, 10.0, 8.0, 0.0, 3.0],
            &[8.0, 9.0, 7.0, 3.0, 0.0],
        ]);
        let tree = neighbor_joining(&d, &labels("a b c d e")).unwrap();
        for (leaf, expected) in [("a", 2.0), ("b", 3.0), ("c", 4.0), ("d", 2.0), ("e", 1.0)] {
            assert!(
                (leaf_length(&tree, leaf) - expected).abs() < 1e-12,
                "{leaf}"
            );
        }
        assert_eq!(tree.to_newick().unwrap(), "(d:2,e:1,(c:4,(a:2,b:3):3):2);");
    }

    #[test]
    fn additive_distances_are_reproduced() {
        let tree = neighbor_joining(
            &matrix(&[
                &[0.0, 0.3, 0.7, 0.8],
                &[0.3, 0.0, 0.8, 0.9],
                &[0.7, 0.8, 0.0, 0.5],
                &[0.8, 0.9, 0.5, 0.0],
            ]),
            &labels("w x y z"),
        )
        .unwrap();
        let total: f64 = tree.ids().map(|id| tree.node(id).branch_length).sum();
        assert!((total - 1.2).abs() < 1e-9, "total {total}");
    }

    #[test]
    fn rejects_fewer_than_three() {
        let err = neighbor_joining(&Matrix::zeros(2), &labels("a b")).unwrap_err();
        assert_eq!(err, PhyloError::TooFewTaxa(2));
    }
}
