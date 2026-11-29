#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba(pub [u8; 4]);

pub trait Colormap {
    /// Maps `t` in `[0, 1]` to a color; values outside are clamped.
    fn map(&self, t: f32) -> Rgba;
}

/// Linear interpolation between evenly spaced color stops.
#[derive(Debug, Clone)]
pub struct Stops(pub Vec<Rgba>);

impl Colormap for Stops {
    fn map(&self, t: f32) -> Rgba {
        match self.0.as_slice() {
            [] => Rgba([0, 0, 0, 0]),
            [only] => *only,
            stops => {
                let scaled = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
                let i = (scaled.floor() as usize).min(stops.len() - 2);
                let f = scaled - i as f32;
                let (a, b) = (stops[i].0, stops[i + 1].0);
                Rgba(std::array::from_fn(|c| {
                    (a[c] as f32 + (b[c] as f32 - a[c] as f32) * f).round() as u8
                }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_and_clamps() {
        let map = Stops(vec![Rgba([0, 0, 0, 255]), Rgba([200, 100, 0, 255])]);
        assert_eq!(map.map(0.5), Rgba([100, 50, 0, 255]));
        assert_eq!(map.map(2.0), Rgba([200, 100, 0, 255]));
    }
}
