#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Minimum {
    pub x: f64,
    pub fx: f64,
    pub iterations: usize,
}

/// Brent's method on `[lo, hi]`.
pub fn brent(_f: impl FnMut(f64) -> f64, _lo: f64, _hi: f64, _tol: f64) -> Minimum {
    todo!("golden-section search with parabolic interpolation")
}
