use std::fmt;

use crate::{Request, Stage};

/// Content address of one stage's output: hash(previous key, stage, version, params).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey([u8; 32]);

impl CacheKey {
    pub fn for_request(request: &Request) -> Self {
        let input = format!(
            "{}|{}",
            request.symbol.as_str(),
            request.species_set.as_str()
        );
        Self(*blake3::hash(input.as_bytes()).as_bytes())
    }

    pub fn then(&self, stage: Stage, params: &[u8]) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.0);
        hasher.update(stage.name().as_bytes());
        hasher.update(&stage.version().to_le_bytes());
        hasher.update(params);
        Self(*hasher.finalize().as_bytes())
    }

    /// Keys for every stage, in order.
    pub fn chain(request: &Request) -> [Self; Stage::ALL.len()] {
        let mut key = Self::for_request(request);
        Stage::ALL.map(|stage| {
            key = key.then(stage, &[]);
            key
        })
    }
}

impl fmt::Display for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl fmt::Debug for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CacheKey({self})")
    }
}

#[cfg(test)]
mod tests {
    use mc_model::{GeneSymbol, SpeciesSet};

    use super::*;

    fn request(set: SpeciesSet) -> Request {
        Request {
            symbol: GeneSymbol::parse("RHO").unwrap(),
            species_set: set,
        }
    }

    #[test]
    fn is_deterministic() {
        let a = CacheKey::chain(&request(SpeciesSet::Mammals));
        let b = CacheKey::chain(&request(SpeciesSet::Mammals));
        assert_eq!(a, b);
    }

    #[test]
    fn differs_by_input_and_stage() {
        let mammals = CacheKey::chain(&request(SpeciesSet::Mammals));
        let verts = CacheKey::chain(&request(SpeciesSet::Vertebrates));
        assert_ne!(mammals[0], verts[0]);
        assert_ne!(mammals[0], mammals[1]);
    }

    #[test]
    fn params_change_key() {
        let root = CacheKey::for_request(&request(SpeciesSet::Mammals));
        assert_ne!(
            root.then(Stage::Tree, b"jc69"),
            root.then(Stage::Tree, b"lg")
        );
    }

    #[test]
    fn displays_as_hex() {
        let key = CacheKey::for_request(&request(SpeciesSet::Mammals));
        assert_eq!(key.to_string().len(), 64);
    }
}
