pub trait Scoring {
    fn score(&self, a: u8, b: u8) -> i32;
}

/// Affine gaps: a gap of length `k` costs `open + (k - 1) * extend`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GapPenalty {
    pub open: i32,
    pub extend: i32,
}

impl GapPenalty {
    pub const BLOSUM62_DEFAULT: Self = Self {
        open: 11,
        extend: 1,
    };

    pub fn cost(self, length: u32) -> i32 {
        match length {
            0 => 0,
            k => self.open + (k as i32 - 1) * self.extend,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchMismatch {
    pub matched: i32,
    pub mismatched: i32,
}

impl Scoring for MatchMismatch {
    fn score(&self, a: u8, b: u8) -> i32 {
        if a.eq_ignore_ascii_case(&b) {
            self.matched
        } else {
            self.mismatched
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_cost() {
        let gaps = GapPenalty::BLOSUM62_DEFAULT;
        assert_eq!(gaps.cost(0), 0);
        assert_eq!(gaps.cost(1), 11);
        assert_eq!(gaps.cost(3), 13);
    }
}
