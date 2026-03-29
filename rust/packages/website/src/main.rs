use axum::{
    middleware,
    Router,
};
use libsql::Builder;
use std::net::SocketAddr;
use tower_http::{normalize_path::NormalizePathLayer, services::ServeDir, trace::TraceLayer};
use tracing::{debug, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use website::{
    cognito::{CognitoSettings, JwksCache},
    environment,
    routes::{auth_routes, health_routes, item_routes, landing_routes},
    state::AppState,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup environment
    environment::setup_env();

    // Setup tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting CRUD Creator application");

    // Load configuration
    let port = environment::app_port();
    let cognito_settings = CognitoSettings::from_env();

    debug!("Server port: {}", port);

    // Initialize database (local file or remote Turso via Secrets Manager)
    let repository = init_database().await?;
    info!("Database initialized successfully");

    // Initialize Cognito
    let jwks_uri = cognito_settings.jwks_uri();
    let jwks_cache = JwksCache::new(jwks_uri.clone());

    // Pre-warm JWKS cache
    match jwks_cache.get_keys().await {
        Ok(_) => info!("JWKS cache warmed successfully"),
        Err(e) => {
            if environment::is_auth_disabled() {
                debug!("Failed to warm JWKS cache with AUTH_DISABLED: {}", e);
            } else {
                return Err(format!("Failed to warm JWKS cache: {}", e).into());
            }
        }
    }

    // Initialize S3 client
    let aws_config = aws_config::load_from_env().await;
    let s3_client = aws_sdk_s3::Client::new(&aws_config);

    // Create app state
    let app_state = AppState {
        repository,
        cognito_settings,
        jwks_cache,
        s3_client,
        media_bucket_name: std::env::var("MEDIA_BUCKET_NAME").unwrap_or_default(),
    };

    // Build router
    let app = Router::new()
        .merge(auth_routes())
        .merge(item_routes())
        .merge(landing_routes())
        .with_state(app_state.clone())
        .nest_service("/assets", ServeDir::new("assets"))
        .merge(health_routes())
        .layer(middleware::from_fn_with_state(
            app_state.clone(),
            website::cognito::middleware::auth_middleware,
        ))
        .layer(NormalizePathLayer::trim_trailing_slash())
        .layer(TraceLayer::new_for_http());

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    info!("Server listening on {}", addr);
    debug!("Visit http://{} in your browser", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

/// Initialize database: local SQLite file or remote Turso via Secrets Manager
async fn init_database() -> Result<db::repository::Repository, Box<dyn std::error::Error>> {
    let env = environment::Environment::current();

    if env.is_local() {
        // Local development: use local SQLite file
        let db_path = environment::database_path();
        debug!("Using local database: {}", db_path);
        let db = Builder::new_local(&db_path).build().await?;
        let conn = db.connect()?;
        let repo = db::repository::Repository::new(conn);
        repo.init().await?;
        Ok(repo)
    } else {
        // Lambda/deployed: read credentials from Secrets Manager
        let secret_name = std::env::var("DB_SECRET_NAME")
            .expect("DB_SECRET_NAME must be set in deployed environments");

        info!("Reading DB credentials from Secrets Manager: {}", secret_name);

        let aws_config = aws_config::load_from_env().await;
        let sm_client = aws_sdk_secretsmanager::Client::new(&aws_config);

        let response = sm_client
            .get_secret_value()
            .secret_id(&secret_name)
            .send()
            .await?;

        let secret_string = response.secret_string()
            .ok_or("DB secret has no string value")?;

        let secret: serde_json::Value = serde_json::from_str(secret_string)?;
        let db_url = secret["db_url"]
            .as_str()
            .ok_or("db_url not found in secret")?;
        let db_token = secret["db_token"]
            .as_str()
            .ok_or("db_token not found in secret")?;

        info!("Connecting to remote Turso database");
        let db = Builder::new_remote(db_url.to_string(), db_token.to_string())
            .build()
            .await?;
        let conn = db.connect()?;
        let repo = db::repository::Repository::new(conn);
        repo.init().await?;
        Ok(repo)
    }
}
