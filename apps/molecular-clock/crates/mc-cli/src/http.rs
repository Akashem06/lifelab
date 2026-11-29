use std::time::{Duration, SystemTime, UNIX_EPOCH};

use mc_fetch::{decode, routes, DataSource, FetchError, RetryPolicy};
use mc_model::{
    wire::{DivergenceResponse, OrthologsResponse},
    GeneSymbol, SpeciesSet,
};
use ureq::Agent;

/// Native transport for the proxy: blocking HTTP with the shared retry policy.
#[derive(Debug)]
pub struct HttpSource {
    base: String,
    agent: Agent,
    retry: RetryPolicy,
}

impl HttpSource {
    pub fn new(base: impl Into<String>) -> Self {
        let config = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(60)))
            .build();
        Self {
            base: base.into(),
            agent: Agent::new_with_config(config),
            retry: RetryPolicy::default(),
        }
    }

    fn get(&self, url: &str, what: &str) -> Result<String, FetchError> {
        let mut attempt = 1;
        loop {
            match self.once(url, what) {
                Ok(body) => return Ok(body),
                Err(err) => match self.retry.next_delay(attempt, &err, jitter()) {
                    Some(delay) => std::thread::sleep(delay),
                    None => return Err(err),
                },
            }
            attempt += 1;
        }
    }

    fn once(&self, url: &str, what: &str) -> Result<String, FetchError> {
        let mut res = self
            .agent
            .get(url)
            .call()
            .map_err(|e| FetchError::Network(e.to_string()))?;
        let retry_after = res
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok());
        decode::status(res.status().as_u16(), retry_after, what)?;
        res.body_mut()
            .read_to_string()
            .map_err(|e| FetchError::Network(e.to_string()))
    }
}

fn jitter() -> f64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    f64::from(nanos % 1000) / 1000.0
}

impl DataSource for HttpSource {
    async fn orthologs(
        &self,
        gene: &GeneSymbol,
        set: SpeciesSet,
    ) -> Result<OrthologsResponse, FetchError> {
        let body = self.get(&routes::orthologs(&self.base, gene, set), gene.as_str())?;
        decode::json(&body)
    }

    async fn divergence(
        &self,
        taxon_a: u32,
        taxon_b: u32,
    ) -> Result<DivergenceResponse, FetchError> {
        let what = format!("{taxon_a}-{taxon_b}");
        let body = self.get(&routes::divergence(&self.base, taxon_a, taxon_b), &what)?;
        decode::json(&body)
    }
}
