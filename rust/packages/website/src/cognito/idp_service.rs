use base64::Engine;
use serde::{Deserialize, Serialize};
use tracing::debug;

use super::settings::CognitoSettings;

#[derive(Debug, Serialize)]
pub struct TokenRequest {
    pub grant_type: String,
    pub client_id: String,
    pub code: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub id_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub refresh_token: Option<String>,
}

pub struct CognitoIDPService {
    settings: CognitoSettings,
}

impl CognitoIDPService {
    pub fn new(settings: CognitoSettings) -> Self {
        Self { settings }
    }

    pub fn authorization_url(&self, state: &str) -> String {
        format!(
            "{}?client_id={}&response_type=code&scope=openid+email+profile&redirect_uri={}&state={}",
            self.settings.auth_endpoint(),
            self.settings.client_id,
            urlencoding::encode(&self.settings.redirect_uri),
            state
        )
    }

    pub async fn exchange_code(
        &self,
        code: &str,
    ) -> Result<TokenResponse, Box<dyn std::error::Error>> {
        debug!("Exchanging authorization code for tokens");

        let client = reqwest::Client::new();

        // Build Basic auth header: base64(client_id:client_secret)
        let credentials = format!("{}:{}", self.settings.client_id, self.settings.client_secret);
        let basic_auth = base64::engine::general_purpose::STANDARD.encode(credentials);

        let params = [
            ("grant_type", "authorization_code"),
            ("client_id", &self.settings.client_id),
            ("code", code),
            ("redirect_uri", &self.settings.redirect_uri),
        ];

        let response = client
            .post(self.settings.token_endpoint())
            .header("Authorization", format!("Basic {}", basic_auth))
            .form(&params)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            debug!("Token exchange failed with status {}: {}", status, body);
            return Err(format!("Token exchange failed: {} {}", status, body).into());
        }

        let token_response = response.json::<TokenResponse>().await?;
        Ok(token_response)
    }

    pub fn logout_url(&self, id_token_hint: Option<&str>) -> String {
        let mut url = format!(
            "{}?client_id={}&logout_uri={}",
            self.settings.logout_endpoint(),
            self.settings.client_id,
            urlencoding::encode(&self.settings.logout_uri)
        );

        if let Some(token) = id_token_hint {
            url.push_str(&format!("&id_token_hint={}", urlencoding::encode(token)));
        }

        url
    }
}
