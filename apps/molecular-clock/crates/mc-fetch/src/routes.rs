use mc_model::{GeneSymbol, SpeciesSet};

/// Proxy endpoint paths. Keep in sync with `proxy/src/routes.ts`.
pub fn orthologs(base: &str, gene: &GeneSymbol, set: SpeciesSet) -> String {
    format!(
        "{}/v1/orthologs/{}?set={}",
        base.trim_end_matches('/'),
        gene.as_str(),
        set.as_str()
    )
}

pub fn divergence(base: &str, taxon_a: u32, taxon_b: u32) -> String {
    let (a, b) = (taxon_a.min(taxon_b), taxon_a.max(taxon_b));
    format!("{}/v1/divergence/{a}/{b}", base.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ortholog_route() {
        let gene = GeneSymbol::parse("rho").unwrap();
        assert_eq!(
            orthologs("https://proxy.dev/", &gene, SpeciesSet::Mammals),
            "https://proxy.dev/v1/orthologs/RHO?set=mammals"
        );
    }

    #[test]
    fn divergence_route_is_order_independent() {
        assert_eq!(divergence("p", 10090, 9606), divergence("p", 9606, 10090));
    }
}
