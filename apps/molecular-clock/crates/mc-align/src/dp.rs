//! Gotoh's three-state dynamic program, shared by pairwise and profile alignment.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// Column pairs `a[i]` with `b[j]`.
    Both,
    /// `a[i]` against a gap.
    OnlyA,
    /// `b[j]` against a gap.
    OnlyB,
}

const STATES: [Step; 3] = [Step::Both, Step::OnlyA, Step::OnlyB];

#[derive(Debug, Clone, Copy)]
pub(crate) struct Gaps {
    pub open: f64,
    pub extend: f64,
}

struct Grid {
    cols: usize,
    score: [Vec<f64>; 3],
    from: [Vec<u8>; 3],
}

impl Grid {
    fn new(rows: usize, cols: usize) -> Self {
        let cells = rows * cols;
        Self {
            cols,
            score: std::array::from_fn(|_| vec![f64::NEG_INFINITY; cells]),
            from: std::array::from_fn(|_| vec![0; cells]),
        }
    }

    fn at(&self, i: usize, j: usize) -> usize {
        i * self.cols + j
    }

    /// Best predecessor state at cell `k`, adding `cost[s]` when leaving state `s`.
    /// Ties prefer `Both`, then `OnlyA`, then `OnlyB`, so tracebacks are repeatable.
    fn best(&self, k: usize, cost: [f64; 3]) -> (f64, u8) {
        (0..3).fold((f64::NEG_INFINITY, 0), |(best, arg), s| {
            let v = self.score[s][k] + cost[s];
            if v > best {
                (v, s as u8)
            } else {
                (best, arg)
            }
        })
    }
}

/// Global alignment of `n` against `m` positions. `sub(i, j)` scores pairing
/// position `i` of A with position `j` of B. Returns the score and the columns.
pub(crate) fn align(
    n: usize,
    m: usize,
    sub: impl Fn(usize, usize) -> f64,
    gaps: Gaps,
) -> (f64, Vec<Step>) {
    let mut g = Grid::new(n + 1, m + 1);
    g.score[0][0] = 0.0;
    let gap_from = |own: usize| -> [f64; 3] {
        std::array::from_fn(|s| if s == own { -gaps.extend } else { -gaps.open })
    };
    for i in 0..=n {
        for j in 0..=m {
            let k = g.at(i, j);
            if i > 0 && j > 0 {
                let (v, s) = g.best(g.at(i - 1, j - 1), [0.0; 3]);
                g.score[0][k] = v + sub(i - 1, j - 1);
                g.from[0][k] = s;
            }
            if i > 0 {
                let (v, s) = g.best(g.at(i - 1, j), gap_from(1));
                g.score[1][k] = v;
                g.from[1][k] = s;
            }
            if j > 0 {
                let (v, s) = g.best(g.at(i, j - 1), gap_from(2));
                g.score[2][k] = v;
                g.from[2][k] = s;
            }
        }
    }
    let (score, last) = g.best(g.at(n, m), [0.0; 3]);
    (score, traceback(&g, n, m, last))
}

fn traceback(g: &Grid, mut i: usize, mut j: usize, mut state: u8) -> Vec<Step> {
    let mut steps = Vec::with_capacity(i + j);
    while i > 0 || j > 0 {
        let s = usize::from(state);
        let step = STATES[s];
        state = g.from[s][g.at(i, j)];
        steps.push(step);
        match step {
            Step::Both => (i, j) = (i - 1, j - 1),
            Step::OnlyA => i -= 1,
            Step::OnlyB => j -= 1,
        }
    }
    steps.reverse();
    steps
}
