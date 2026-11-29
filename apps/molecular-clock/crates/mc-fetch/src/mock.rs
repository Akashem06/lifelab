use std::collections::HashMap;

use mc_model::{
    wire::{DivergenceResponse, OrthologsResponse},
    GeneSymbol, SpeciesSet,
};

use crate::{DataSource, FetchError};

/// In-memory source for tests and offline fixtures.
#[derive(Debug, Default, Clone)]
pub struct MockSource {
    orthologs: HashMap<(String, SpeciesSet), OrthologsResponse>,
    divergences: HashMap<(u32, u32), f64>,
}

impl MockSource {
    pub fn with_orthologs(mut self, set: SpeciesSet, response: OrthologsResponse) -> Self {
        self.orthologs
            .insert((response.gene.clone(), set), response);
        self
    }

    pub fn with_divergence(mut self, a: u32, b: u32, mya: f64) -> Self {
        self.divergences.insert((a.min(b), a.max(b)), mya);
        self
    }
}

impl DataSource for MockSource {
    async fn orthologs(
        &self,
        gene: &GeneSymbol,
        set: SpeciesSet,
    ) -> Result<OrthologsResponse, FetchError> {
        self.orthologs
            .get(&(gene.as_str().to_owned(), set))
            .cloned()
            .ok_or_else(|| FetchError::NotFound(gene.as_str().to_owned()))
    }

    async fn divergence(
        &self,
        taxon_a: u32,
        taxon_b: u32,
    ) -> Result<DivergenceResponse, FetchError> {
        let key = (taxon_a.min(taxon_b), taxon_a.max(taxon_b));
        let mya = *self
            .divergences
            .get(&key)
            .ok_or_else(|| FetchError::NotFound(format!("{}-{}", key.0, key.1)))?;
        Ok(DivergenceResponse {
            taxon_a: key.0,
            taxon_b: key.1,
            mya,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_registered_divergence_in_either_order() {
        let source = MockSource::default().with_divergence(9606, 10090, 87.0);
        let got = pollster::block_on(source.divergence(10090, 9606)).unwrap();
        assert_eq!(got.mya, 87.0);
    }

    #[test]
    fn missing_gene_is_not_found() {
        let gene = GeneSymbol::parse("RHO").unwrap();
        let err = pollster::block_on(MockSource::default().orthologs(&gene, SpeciesSet::Mammals));
        assert_eq!(err, Err(FetchError::NotFound("RHO".into())));
    }
}
