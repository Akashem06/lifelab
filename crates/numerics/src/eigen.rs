use crate::Matrix;

/// Eigendecomposition of a rate matrix, so that `exp(Qt) = U diag(exp(lambda t)) U^-1`.
#[derive(Debug, Clone)]
pub struct Eigen {
    pub values: Vec<f64>,
    pub vectors: Matrix,
    pub inverse: Matrix,
}

/// Decomposes a time-reversible rate matrix via its symmetrized form.
pub fn decompose_reversible(_rates: &Matrix, _freqs: &[f64]) -> Eigen {
    todo!("symmetrize with sqrt(pi), Jacobi eigenvalue iteration, unsymmetrize")
}
