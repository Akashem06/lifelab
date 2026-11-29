use numerics::Matrix;

/// Continuous-time Markov model of substitution at one site.
pub trait SubstitutionModel {
    fn states(&self) -> usize;
    fn frequencies(&self) -> &[f64];
    /// `P(t) = exp(Qt)` for a branch of `t` substitutions per site.
    fn transition(&self, t: f64) -> Matrix;
}

/// Equal rates and equal frequencies over `n` states. Has a closed-form `P(t)`.
#[derive(Debug, Clone)]
pub struct Jc69 {
    freqs: Vec<f64>,
}

impl Jc69 {
    pub fn new(states: usize) -> Self {
        Self {
            freqs: vec![1.0 / states as f64; states],
        }
    }
}

impl SubstitutionModel for Jc69 {
    fn states(&self) -> usize {
        self.freqs.len()
    }

    fn frequencies(&self) -> &[f64] {
        &self.freqs
    }

    fn transition(&self, t: f64) -> Matrix {
        let n = self.states() as f64;
        let decay = (-n / (n - 1.0) * t).exp();
        let same = 1.0 / n + (n - 1.0) / n * decay;
        let diff = (1.0 - decay) / n;
        let mut p = Matrix::zeros(self.states());
        for i in 0..self.states() {
            for j in 0..self.states() {
                p[(i, j)] = if i == j { same } else { diff };
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_sum_to_one() {
        for states in [4, 20] {
            let p = Jc69::new(states).transition(0.37);
            for i in 0..states {
                assert!((p.row(i).iter().sum::<f64>() - 1.0).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn zero_length_is_identity() {
        assert_eq!(Jc69::new(4).transition(0.0), Matrix::identity(4));
    }
}
