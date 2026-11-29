//! Milestone 1 check: our RHO tree against Ensembl's published gene tree, offline.

use std::collections::HashMap;

use mc_fetch::{decode, MockSource};
use mc_model::{wire::OrthologsResponse, GeneSymbol, SpeciesSet, Tree};
use mc_phylo::compare::{robinson_foulds, splits};
use mc_pipeline::{run_tree, Request};
use worker_bridge::{NeverCancel, NullSink};

fn fixture(name: &str) -> String {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn rho_tree_matches_ensembl_topology() {
    let orthologs: OrthologsResponse = decode::json(&fixture("rho_orthologs.json")).unwrap();
    let species: HashMap<String, String> = orthologs
        .records
        .iter()
        .map(|r| (r.protein_id.clone(), r.species.clone()))
        .collect();
    let taxa: Vec<&str> = orthologs
        .records
        .iter()
        .map(|r| r.species.as_str())
        .collect();
    assert_eq!(taxa.len(), 10);

    let source = MockSource::default().with_orthologs(SpeciesSet::Vertebrates, orthologs.clone());
    let request = Request {
        symbol: GeneSymbol::parse("RHO").unwrap(),
        species_set: SpeciesSet::Vertebrates,
    };
    let ours = pollster::block_on(run_tree(&source, &request, &NullSink, &NeverCancel))
        .unwrap()
        .tree;

    let mut ensembl = Tree::from_newick(fixture("rho_ensembl_genetree.nwk").trim()).unwrap();
    ensembl.relabel(|id| species.get(id).cloned());

    let rf = robinson_foulds(&ours, &ensembl, &taxa).unwrap();
    let max = 2 * (taxa.len() - 3);
    println!(
        "ours: {}\nRF to Ensembl = {rf} of max {max}",
        ours.to_newick().unwrap()
    );

    let ours_splits = splits(&ours, &taxa).unwrap();
    let well_supported = Tree::from_newick(WELL_SUPPORTED).unwrap();
    for clade in splits(&well_supported, &taxa).unwrap() {
        assert!(
            ours_splits.contains(&clade),
            "missing a well-supported clade"
        );
    }
    // NJ and Ensembl differ only in how primates, rodents and laurasiatherians branch.
    assert!(rf <= 4, "RF to Ensembl grew to {rf}");
}

/// Clades every source agrees on; the placental root is left unresolved.
const WELL_SUPPORTED: &str = "(((((homo_sapiens,pan_troglodytes),macaca_mulatta),\
(mus_musculus,rattus_norvegicus),canis_lupus_familiaris,bos_taurus),monodelphis_domestica),\
gallus_gallus,danio_rerio);";
