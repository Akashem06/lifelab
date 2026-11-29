use serde::{Deserialize, Serialize};

use crate::ModelError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GeneSymbol(String);

impl GeneSymbol {
    pub fn parse(raw: &str) -> Result<Self, ModelError> {
        let symbol = raw.trim().to_ascii_uppercase();
        let valid = !symbol.is_empty()
            && symbol.len() <= 32
            && symbol
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if valid {
            Ok(Self(symbol))
        } else {
            Err(ModelError::InvalidGeneSymbol(raw.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpeciesSet {
    Mammals,
    Vertebrates,
    Curated50,
}

impl SpeciesSet {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mammals => "mammals",
            Self::Vertebrates => "vertebrates",
            Self::Curated50 => "curated-50",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_symbols() {
        assert_eq!(GeneSymbol::parse(" rho ").unwrap().as_str(), "RHO");
    }

    #[test]
    fn rejects_path_like_symbols() {
        assert!(GeneSymbol::parse("../etc").is_err());
        assert!(GeneSymbol::parse("").is_err());
    }
}
