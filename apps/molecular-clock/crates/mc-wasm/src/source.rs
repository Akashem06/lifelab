use js_sys::{Function, Promise};
use mc_fetch::{decode, routes, DataSource, FetchError};
use mc_model::{
    wire::{DivergenceResponse, OrthologsResponse},
    GeneSymbol, SpeciesSet,
};
use serde::Deserialize;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

#[derive(Debug, Deserialize)]
struct RawResponse {
    status: u16,
    body: String,
    retry_after_secs: Option<u32>,
}

/// Browser transport: delegates HTTP to a JS `fetch` wrapper, keeps decoding in Rust.
#[derive(Debug)]
pub struct JsSource {
    base: String,
    fetch_text: Function,
}

impl JsSource {
    pub fn new(base: String, fetch_text: Function) -> Self {
        Self { base, fetch_text }
    }

    async fn get(&self, url: &str) -> Result<String, FetchError> {
        let promise: Promise = self
            .fetch_text
            .call1(&JsValue::NULL, &JsValue::from_str(url))
            .map_err(network)?
            .unchecked_into();
        let value = JsFuture::from(promise).await.map_err(network)?;
        let raw: RawResponse =
            serde_wasm_bindgen::from_value(value).map_err(|e| FetchError::Decode(e.to_string()))?;
        decode::status(raw.status, raw.retry_after_secs, url)?;
        Ok(raw.body)
    }
}

fn network(err: JsValue) -> FetchError {
    FetchError::Network(err.as_string().unwrap_or_else(|| format!("{err:?}")))
}

impl DataSource for JsSource {
    async fn orthologs(
        &self,
        gene: &GeneSymbol,
        set: SpeciesSet,
    ) -> Result<OrthologsResponse, FetchError> {
        decode::json(&self.get(&routes::orthologs(&self.base, gene, set)).await?)
    }

    async fn divergence(
        &self,
        taxon_a: u32,
        taxon_b: u32,
    ) -> Result<DivergenceResponse, FetchError> {
        decode::json(
            &self
                .get(&routes::divergence(&self.base, taxon_a, taxon_b))
                .await?,
        )
    }
}
