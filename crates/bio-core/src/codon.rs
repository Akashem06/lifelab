use crate::BioError;

/// NCBI translation table 1, indexed in TCAG order.
const STANDARD_TABLE: &[u8; 64] =
    b"FFLLSSSSYY**CC*WLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG";

fn base_index(base: u8) -> Option<usize> {
    match base.to_ascii_uppercase() {
        b'T' => Some(0),
        b'C' => Some(1),
        b'A' => Some(2),
        b'G' => Some(3),
        _ => None,
    }
}

pub fn translate_codon(codon: &[u8]) -> Result<u8, BioError> {
    let invalid = || BioError::InvalidCodon(String::from_utf8_lossy(codon).into_owned());
    let [a, b, c] = codon else {
        return Err(invalid());
    };
    let index = |x: u8| base_index(x).ok_or_else(invalid);
    Ok(STANDARD_TABLE[index(*a)? * 16 + index(*b)? * 4 + index(*c)?])
}

pub fn is_synonymous(a: &[u8], b: &[u8]) -> Result<bool, BioError> {
    Ok(translate_codon(a)? == translate_codon(b)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_known_codons() {
        assert_eq!(translate_codon(b"ATG").unwrap(), b'M');
        assert_eq!(translate_codon(b"TGG").unwrap(), b'W');
        assert_eq!(translate_codon(b"TAA").unwrap(), b'*');
        assert_eq!(translate_codon(b"ggc").unwrap(), b'G');
    }

    #[test]
    fn detects_synonymous_change() {
        assert!(is_synonymous(b"CTT", b"CTG").unwrap());
        assert!(!is_synonymous(b"CTT", b"ATT").unwrap());
    }

    #[test]
    fn rejects_bad_codon() {
        assert!(translate_codon(b"AT").is_err());
        assert!(translate_codon(b"ANG").is_err());
    }
}
