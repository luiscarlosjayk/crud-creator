use std::env;

#[derive(Debug, Clone)]
pub struct CognitoSettings {
    pub user_pool_id: String,
    pub client_id: String,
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
                domain: String::new(),
                redirect_uri: String::new(),
                logout_uri: String::new(),
                region: "us-east-1".to_string(),
            };
        }

        Self {
            user_pool_id: env::var("COGNITO_USER_POOL_ID")
                .expect("COGNITO_USER_POOL_ID not set"),
            client_id: env::var("COGNITO_CLIENT_ID").expect("COGNITO_CLIENT_ID not set"),
            domain: env::var("COGNITO_DOMAIN").expect("COGNITO_DOMAIN not set"),
            redirect_uri: env::var("COGNITO_REDIRECT_URI")
                .expect("COGNITO_REDIRECT_URI not set"),
            logout_uri: env::var("COGNITO_LOGOUT_URI").expect("COGNITO_LOGOUT_URI not set"),
            region: env::var("COGNITO_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
        }
    }

    pub fn auth_endpoint(&self) -> String {
        format!("https://{}/oauth2/authorize", self.domain)
    }

    pub fn token_endpoint(&self) -> String {
        format!("https://{}/oauth2/token", self.domain)
    }

    pub fn jwks_uri(&self) -> String {
        format!(
            "https://cognito-idp.{}.amazonaws.com/{}/.well-known/jwks.json",
            self.region, self.user_pool_id
        )
    }

    pub fn logout_endpoint(&self) -> String {
        format!("https://{}/logout", self.domain)
    }
}
