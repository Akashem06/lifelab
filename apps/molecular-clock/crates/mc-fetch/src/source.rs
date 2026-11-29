use mc_model::{
    wire::{DivergenceResponse, OrthologsResponse},
    GeneSymbol, SpeciesSet,
};

use crate::FetchError;

/// Futures are not `Send`: in the browser they run on a single-threaded executor.
#[allow(async_fn_in_trait)]
pub trait DataSource {
    async fn orthologs(
        &self,
        gene: &GeneSymbol,
        set: SpeciesSet,
    ) -> Result<OrthologsResponse, FetchError>;

    async fn divergence(
        &self,
        taxon_a: u32,
        taxon_b: u32,
    ) -> Result<DivergenceResponse, FetchError>;
}
