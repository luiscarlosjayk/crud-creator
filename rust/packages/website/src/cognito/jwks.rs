use jsonwebtoken::jwk::JwkSet;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::debug;

#[derive(Debug, Clone)]
pub struct JwksCache {
    cache: Arc<RwLock<Option<JwkSet>>>,
    jwks_uri: String,
}

impl JwksCache {
    pub fn new(jwks_uri: String) -> Self {
        Self {
            cache: Arc::new(RwLock::new(None)),
            jwks_uri,
        }
    }

    pub async fn get_keys(&self) -> Result<JwkSet, Box<dyn std::error::Error>> {
        {
            let cache = self.cache.read().await;
            if let Some(keys) = cache.as_ref() {
                debug!("Returning cached JWKS");
                return Ok(keys.clone());
            }
        }

        debug!("Fetching JWKS from {}", self.jwks_uri);

        let client = reqwest::Client::builder()
            .build()?;
        let response = client
            .get(&self.jwks_uri)
            .send()
            .await?
            .json::<JwkSet>()
            .await?;

        {
            let mut cache = self.cache.write().await;
            *cache = Some(response.clone());
        }

        Ok(response)
    }

    pub async fn refresh(&self) -> Result<JwkSet, Box<dyn std::error::Error>> {
        debug!("Refreshing JWKS");
        let client = reqwest::Client::builder()
            .build()?;
        let response = client
            .get(&self.jwks_uri)
            .send()
            .await?
            .json::<JwkSet>()
            .await?;

        {
            let mut cache = self.cache.write().await;
            *cache = Some(response.clone());
        }

        Ok(response)
    }
}
