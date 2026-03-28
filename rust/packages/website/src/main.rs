use axum::{
    middleware,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use libsql::Builder;
use std::net::SocketAddr;
use tower_http::{normalize_path::NormalizePathLayer, trace::TraceLayer};
use tracing::{debug, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use website::{
    cognito::{CognitoSettings, JwksCache},
    environment,
    html::pages::LandingPage,
    routes::{auth_routes, health_routes, item_routes},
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
    let db_path = environment::database_path();
    let port = environment::app_port();
    let cognito_settings = CognitoSettings::from_env();

    debug!("Database path: {}", db_path);
    debug!("Server port: {}", port);

    // Initialize database
    let db = Builder::new_local(&db_path).build().await?;
    let conn = db.connect()?;

    let repository = db::repository::Repository::new(conn);
    repository.init().await?;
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
        .with_state(app_state.clone())
        .route("/", get(landing_page_handler))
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

async fn landing_page_handler() -> impl IntoResponse {
    Html(LandingPage::render())
}
