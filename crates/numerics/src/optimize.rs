#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Minimum {
    pub x: f64,
    pub fx: f64,
    pub iterations: usize,
}

const GOLDEN: f64 = 0.381_966_011_250_105_1;
const MAX_ITERATIONS: usize = 200;

/// Brent's method on `[lo, hi]`: golden-section steps, with parabolic steps when
/// they stay safely inside the bracket. Stops when the bracket is within `tol` of `x`.
pub fn brent(mut f: impl FnMut(f64) -> f64, lo: f64, hi: f64, tol: f64) -> Minimum {
    let (mut a, mut b) = (lo.min(hi), lo.max(hi));
    let mut x = a + GOLDEN * (b - a);
    let (mut w, mut v) = (x, x);
    let mut fx = f(x);
    let (mut fw, mut fv) = (fx, fx);
    let (mut step, mut prev_step) = (0.0_f64, 0.0_f64);

    for iteration in 0..MAX_ITERATIONS {
        let mid = 0.5 * (a + b);
        let tol1 = tol * x.abs() + 1e-12;
        let tol2 = 2.0 * tol1;
        if (x - mid).abs() <= tol2 - 0.5 * (b - a) {
            return Minimum {
                x,
                fx,
                iterations: iteration,
            };
        }

        let parabolic = (prev_step.abs() > tol1)
            .then(|| parabola(x, w, v, fx, fw, fv))
            .flatten()
            .filter(|&(p, q)| {
                p.abs() < (0.5 * q * prev_step).abs() && p > q * (a - x) && p < q * (b - x)
            });
        prev_step = step;
        step = match parabolic {
            Some((p, q)) => {
                let d = p / q;
                let u = x + d;
                if u - a < tol2 || b - u < tol2 {
                    tol1.copysign(mid - x)
                } else {
                    d
                }
            }
            None => {
                prev_step = if x >= mid { a - x } else { b - x };
                GOLDEN * prev_step
            }
        };

        let u = if step.abs() >= tol1 {
            x + step
        } else {
            x + tol1.copysign(step)
        };
        let fu = f(u);
        if fu <= fx {
            if u >= x {
                a = x
            } else {
                b = x
            }
            (v, fv, w, fw, x, fx) = (w, fw, x, fx, u, fu);
        } else {
            if u < x {
                a = u
            } else {
                b = u
            }
            if fu <= fw || w == x {
                (v, fv, w, fw) = (w, fw, u, fu);
            } else if fu <= fv || v == x || v == w {
                (v, fv) = (u, fu);
            }
        }
    }
    Minimum {
        x,
        fx,
        iterations: MAX_ITERATIONS,
    }
}

/// Numerator and denominator of the step to the vertex of the parabola through
/// `(x, fx)`, `(w, fw)`, `(v, fv)`, with `q >= 0`.
fn parabola(x: f64, w: f64, v: f64, fx: f64, fw: f64, fv: f64) -> Option<(f64, f64)> {
    let r = (x - w) * (fx - fv);
    let q = (x - v) * (fx - fw);
    let p = (x - v) * q - (x - w) * r;
    let q = 2.0 * (q - r);
    match q {
        q if q > 0.0 => Some((-p, q)),
        q if q < 0.0 => Some((p, -q)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn finds_parabola_vertex_quickly() {
        let m = brent(|x| (x - 1.5).powi(2) + 2.0, 0.0, 4.0, 1e-8);
        assert!((m.x - 1.5).abs() < 1e-6, "{m:?}");
        assert!((m.fx - 2.0).abs() < 1e-12);
        assert!(m.iterations < 10, "{m:?}");
    }

    #[test]
    fn finds_cosine_minimum() {
        let m = brent(f64::cos, 2.0, 4.0, 1e-10);
        assert!((m.x - std::f64::consts::PI).abs() < 1e-6, "{m:?}");
    }

    #[test]
    fn minimum_on_the_edge() {
        let m = brent(|x| x, 0.0, 1.0, 1e-8);
        assert!(m.x < 1e-6, "{m:?}");
    }

    #[test]
    fn accepts_reversed_bounds() {
        let m = brent(|x| (x - 0.3).powi(2), 1.0, 0.0, 1e-8);
        assert!((m.x - 0.3).abs() < 1e-6, "{m:?}");
    }

    proptest! {
        #[test]
        fn finds_any_interior_vertex(c in 0.01f64..9.99, k in 0.1f64..10.0) {
            let m = brent(|x| k * (x - c).powi(2), 0.0, 10.0, 1e-9);
            prop_assert!((m.x - c).abs() < 1e-5, "{:?}", m);
        }
    }
}
