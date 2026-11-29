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

const BLOSUM62_ORDER: &[u8; 20] = b"ARNDCQEGHILKMFPSTWYV";

#[rustfmt::skip]
const BLOSUM62_TABLE: [[i8; 20]; 20] = [
    [ 4, -1, -2, -2,  0, -1, -1,  0, -2, -1, -1, -1, -1, -2, -1,  1,  0, -3, -2,  0],
    [-1,  5,  0, -2, -3,  1,  0, -2,  0, -3, -2,  2, -1, -3, -2, -1, -1, -3, -2, -3],
    [-2,  0,  6,  1, -3,  0,  0,  0,  1, -3, -3,  0, -2, -3, -2,  1,  0, -4, -2, -3],
    [-2, -2,  1,  6, -3,  0,  2, -1, -1, -3, -4, -1, -3, -3, -1,  0, -1, -4, -3, -3],
    [ 0, -3, -3, -3,  9, -3, -4, -3, -3, -1, -1, -3, -1, -2, -3, -1, -1, -2, -2, -1],
    [-1,  1,  0,  0, -3,  5,  2, -2,  0, -3, -2,  1,  0, -3, -1,  0, -1, -2, -1, -2],
    [-1,  0,  0,  2, -4,  2,  5, -2,  0, -3, -3,  1, -2, -3, -1,  0, -1, -3, -2, -2],
    [ 0, -2,  0, -1, -3, -2, -2,  6, -2, -4, -4, -2, -3, -3, -2,  0, -2, -2, -3, -3],
    [-2,  0,  1, -1, -3,  0,  0, -2,  8, -3, -3, -1, -2, -1, -2, -1, -2, -2,  2, -3],
    [-1, -3, -3, -3, -1, -3, -3, -4, -3,  4,  2, -3,  1,  0, -3, -2, -1, -3, -1,  3],
    [-1, -2, -3, -4, -1, -2, -3, -4, -3,  2,  4, -2,  2,  0, -3, -2, -1, -2, -1,  1],
    [-1,  2,  0, -1, -3,  1,  1, -2, -1, -3, -2,  5, -1, -3, -1,  0, -1, -3, -2, -2],
    [-1, -1, -2, -3, -1,  0, -2, -3, -2,  1,  2, -1,  5,  0, -2, -1, -1, -1, -1,  1],
    [-2, -3, -3, -3, -2, -3, -3, -3, -1,  0,  0, -3,  0,  6, -4, -2, -2,  1,  3, -1],
    [-1, -2, -2, -1, -3, -1, -1, -2, -2, -3, -3, -1, -2, -4,  7, -1, -1, -4, -3, -2],
    [ 1, -1,  1,  0, -1,  0,  0,  0, -1, -2, -2,  0, -1, -2, -1,  4,  1, -3, -2, -2],
    [ 0, -1,  0, -1, -1, -1, -1, -2, -2, -1, -1, -1, -1, -2, -1,  1,  5, -2, -2,  0],
    [-3, -3, -4, -4, -2, -2, -3, -2, -2, -3, -2, -3, -1,  1, -4, -3, -2, 11,  2, -3],
    [-2, -2, -2, -3, -2, -1, -2, -3,  2, -1, -1, -2, -1,  3, -3, -2, -2,  2,  7, -1],
    [ 0, -3, -3, -3, -1, -2, -2, -3, -3,  3,  1, -2,  1, -1, -2, -2,  0, -3, -1,  4],
];

const UNKNOWN: i32 = -1;
const STOP: i32 = -4;

/// BLOSUM62 (Henikoff and Henikoff, 1992). `X` and other unknowns score -1, stops -4.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Blosum62;

impl Blosum62 {
    fn index(residue: u8) -> Option<usize> {
        let upper = residue.to_ascii_uppercase();
        BLOSUM62_ORDER.iter().position(|&r| r == upper)
    }
}

impl Scoring for Blosum62 {
    fn score(&self, a: u8, b: u8) -> i32 {
        match (Self::index(a), Self::index(b)) {
            (Some(i), Some(j)) => i32::from(BLOSUM62_TABLE[i][j]),
            _ if a == b'*' || b == b'*' => STOP,
            _ => UNKNOWN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blosum62_is_symmetric() {
        for (i, row) in BLOSUM62_TABLE.iter().enumerate() {
            for (j, &v) in row.iter().enumerate() {
                assert_eq!(v, BLOSUM62_TABLE[j][i], "{i},{j}");
            }
        }
    }

    #[test]
    fn blosum62_known_values() {
        let s = Blosum62;
        assert_eq!(s.score(b'W', b'W'), 11);
        assert_eq!(s.score(b'W', b'G'), -2);
        assert_eq!(s.score(b'L', b'I'), 2);
        assert_eq!(s.score(b'c', b'C'), 9);
        assert_eq!(s.score(b'X', b'A'), UNKNOWN);
        assert_eq!(s.score(b'*', b'A'), STOP);
    }

    #[test]
    fn blosum62_diagonal_beats_its_row() {
        for (i, row) in BLOSUM62_TABLE.iter().enumerate() {
            assert!(row.iter().enumerate().all(|(j, &v)| j == i || v < row[i]));
        }
    }

    #[test]
    fn affine_cost() {
        let gaps = GapPenalty::BLOSUM62_DEFAULT;
        assert_eq!(gaps.cost(0), 0);
        assert_eq!(gaps.cost(1), 11);
        assert_eq!(gaps.cost(3), 13);
    }
}
