//! JSON shapes served by the proxy. TypeScript types are generated from these
//! with `cargo test -p mc-model --features ts`, so the two sides cannot drift.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct OrthologRecord {
    pub species: String,
    pub taxon_id: u32,
    pub protein_id: String,
    pub protein: String,
    pub cds: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct OrthologsResponse {
    pub gene: String,
    pub species_set: String,
    pub records: Vec<OrthologRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DivergenceResponse {
    pub taxon_a: u32,
    pub taxon_b: u32,
    pub mya: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StructureResponse {
    pub uniprot: String,
    pub model_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
    pub retry_after_secs: Option<u32>,
}
