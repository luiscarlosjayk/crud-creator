use std::env;

use crate::environment;

#[derive(Debug, Clone)]
pub struct CognitoSettings {
    pub user_pool_id: String,
    pub client_id: String,
    pub client_secret: String,
    pub domain: String,
    pub redirect_uri: String,
    pub logout_uri: String,
    pub region: String,
}

impl CognitoSettings {
    pub fn from_env() -> Self {
        let auth_disabled = env::var("AUTH_DISABLED")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        if auth_disabled {
            return Self {
                user_pool_id: String::new(),
                client_id: String::new(),
                client_secret: String::new(),
                domain: String::new(),
                redirect_uri: String::new(),
                logout_uri: String::new(),
                region: "us-east-1".to_string(),
            };
        }

        // COGNITO_DOMAIN comes from CDK as a full URL (e.g., "https://auth.example.com")
        let domain = env::var("COGNITO_DOMAIN").expect("COGNITO_DOMAIN not set");

        Self {
            user_pool_id: env::var("COGNITO_USER_POOL_ID")
                .expect("COGNITO_USER_POOL_ID not set"),
            client_id: env::var("COGNITO_CLIENT_ID").expect("COGNITO_CLIENT_ID not set"),
            client_secret: env::var("COGNITO_CLIENT_SECRET")
                .expect("COGNITO_CLIENT_SECRET not set"),
            domain,
            redirect_uri: env::var("COGNITO_REDIRECT_URI")
                .expect("COGNITO_REDIRECT_URI not set"),
            logout_uri: env::var("COGNITO_LOGOUT_URI")
                .unwrap_or_else(|_| {
                    let redirect = env::var("COGNITO_REDIRECT_URI").unwrap_or_default();
                    redirect.replace("/auth/callback", "")
                }),
            region: env::var("COGNITO_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
        }
    }

    /// Domain already includes https:// from CDK (e.g., "https://auth.example.com")
    pub fn auth_endpoint(&self) -> String {
        format!("{}/oauth2/authorize", self.domain)
    }

    pub fn token_endpoint(&self) -> String {
        format!("{}/oauth2/token", self.domain)
    }

    pub fn jwks_uri(&self) -> String {
        format!(
            "https://cognito-idp.{}.amazonaws.com/{}/.well-known/jwks.json",
            self.region, self.user_pool_id
        )
    }

    pub fn logout_endpoint(&self) -> String {
        format!("{}/logout", self.domain)
    }

    /// Whether cookies should use the Secure flag (true for all envs except local)
    pub fn is_secure(&self) -> bool {
        !environment::Environment::current().is_local()
    }
}
