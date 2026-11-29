//! JS-facing API. Adapters only: all logic lives in the pipeline crates.
//!
//! `load_gene` runs in the compute worker. `TimelineView` runs on the main
//! thread so slider queries never wait behind a pipeline run (ADR 0006).

mod js_bridge;
mod source;

use js_sys::{Function, Int32Array};
use mc_model::{GeneSymbol, SpeciesSet};
use mc_pipeline::Request;
use mc_timeline::Timeline;
use wasm_bindgen::prelude::*;

use crate::{
    js_bridge::{JsCancel, JsProgress},
    source::JsSource,
};

/// Runs the full pipeline and returns the timeline as bytes for `TimelineView`.
///
/// `fetch_text(url)` must resolve to `{ status, body, retry_after_secs }`.
/// `cancel_flag` is a one-element Int32Array over a SharedArrayBuffer; non-zero cancels.
#[wasm_bindgen]
pub async fn load_gene(
    symbol: String,
    species_set: JsValue,
    proxy_base: String,
    fetch_text: Function,
    on_progress: Function,
    cancel_flag: Int32Array,
) -> Result<Vec<u8>, JsError> {
    let request = Request {
        symbol: GeneSymbol::parse(&symbol)?,
        species_set: serde_wasm_bindgen::from_value::<SpeciesSet>(species_set)?,
    };
    let source = JsSource::new(proxy_base, fetch_text);
    let timeline = mc_pipeline::run(
        &source,
        &request,
        &JsProgress::new(on_progress),
        &JsCancel::new(cancel_flag),
    )
    .await?;
    Ok(serde_json::to_vec(&timeline)?)
}

#[wasm_bindgen]
#[derive(Debug)]
pub struct TimelineView(Timeline);

#[wasm_bindgen]
impl TimelineView {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<TimelineView, JsError> {
        Ok(Self(serde_json::from_slice(bytes)?))
    }

    pub fn oldest_mya(&self) -> f64 {
        self.0.oldest_mya()
    }

    pub fn state_at(&self, mya: f64) -> Result<JsValue, JsError> {
        Ok(serde_wasm_bindgen::to_value(&self.0.state_at(mya))?)
    }

    pub fn site_history(&self, site: u32) -> Result<JsValue, JsError> {
        let events: Vec<_> = self.0.site_history(site).collect();
        Ok(serde_wasm_bindgen::to_value(&events)?)
    }
}
