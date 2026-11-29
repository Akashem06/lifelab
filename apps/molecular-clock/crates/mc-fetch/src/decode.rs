use serde::de::DeserializeOwned;

use crate::FetchError;

pub fn json<T: DeserializeOwned>(body: &str) -> Result<T, FetchError> {
    serde_json::from_str(body).map_err(|e| FetchError::Decode(e.to_string()))
}

pub fn status(code: u16, retry_after_secs: Option<u32>, what: &str) -> Result<(), FetchError> {
    match code {
        200..=299 => Ok(()),
        404 => Err(FetchError::NotFound(what.to_owned())),
        429 => Err(FetchError::RateLimited { retry_after_secs }),
        other => Err(FetchError::Upstream(other)),
    }
}

#[cfg(test)]
mod tests {
    use mc_model::wire::DivergenceResponse;

    use super::*;

    #[test]
    fn decodes_divergence() {
        let body = r#"{"taxon_a":9606,"taxon_b":10090,"mya":87.0}"#;
        let parsed: DivergenceResponse = json(body).unwrap();
        assert_eq!(parsed.mya, 87.0);
    }

    #[test]
    fn maps_status_codes() {
        assert!(status(200, None, "x").is_ok());
        assert_eq!(
            status(429, Some(3), "x"),
            Err(FetchError::RateLimited {
                retry_after_secs: Some(3)
            })
        );
        assert_eq!(status(503, None, "x"), Err(FetchError::Upstream(503)));
    }
}
