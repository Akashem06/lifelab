/// UPGMA merge order over a distance matrix. Clusters `0..n` are the inputs and the
/// `k`-th merge creates cluster `n + k`. Only the order matters for a guide tree.
pub(crate) fn upgma(distances: &[Vec<f64>]) -> Vec<(usize, usize)> {
    let n = distances.len();
    let mut d: Vec<Vec<f64>> = distances.to_vec();
    let mut size = vec![1.0; n];
    let mut alive: Vec<usize> = (0..n).collect();
    let mut merges = Vec::with_capacity(n.saturating_sub(1));

    while alive.len() > 1 {
        let (x, y) = closest(&d, &alive);
        let id = d.len();
        let row: Vec<f64> = (0..id)
            .map(|k| (size[x] * d[x][k] + size[y] * d[y][k]) / (size[x] + size[y]))
            .collect();
        for (k, &v) in row.iter().enumerate() {
            d[k].push(v);
        }
        d.push(row.into_iter().chain([0.0]).collect());
        size.push(size[x] + size[y]);
        alive.retain(|&c| c != x && c != y);
        alive.push(id);
        merges.push((x, y));
    }
    merges
}

fn closest(d: &[Vec<f64>], alive: &[usize]) -> (usize, usize) {
    let mut best = (alive[0], alive[1]);
    for (i, &a) in alive.iter().enumerate() {
        for &b in &alive[i + 1..] {
            if d[a][b] < d[best.0][best.1] {
                best = (a, b);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_closest_first() {
        let d = vec![
            vec![0.0, 0.1, 0.8, 0.9],
            vec![0.1, 0.0, 0.7, 0.8],
            vec![0.8, 0.7, 0.0, 0.2],
            vec![0.9, 0.8, 0.2, 0.0],
        ];
        assert_eq!(upgma(&d), vec![(0, 1), (2, 3), (4, 5)]);
    }

    #[test]
    fn single_input_needs_no_merge() {
        assert!(upgma(&[vec![0.0]]).is_empty());
    }
}
