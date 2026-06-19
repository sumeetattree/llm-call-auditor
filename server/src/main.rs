use std::sync::Arc;

use axum::routing::get;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use server::{api::mcp::McpServer, app_context::AppContext, database};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init();

    let app_context = AppContext::new(database::init().await);

    let config = StreamableHttpServerConfig::default();

    let service = StreamableHttpService::new(
        move || {
            Ok(McpServer {
                context: app_context.clone(),
            })
        },
        Arc::new(LocalSessionManager::default()),
        config,
    );

    let router = axum::Router::new()
        .route("/health", get(async || "OK"))
        .nest_service("/mcp", service)
        .layer(CorsLayer::permissive());

    let addr = format!(
        "0.0.0.0:{}",
        std::env::var("PORT").expect("PORT should be.")
    );

    let listener = TcpListener::bind(&addr).await?;

    tracing::info!("Listening on: {}", &addr);

    axum::serve(listener, router).await?;

    Ok(())
}

fn init() {
    dotenvy::dotenv().ok();

    fmt().with_env_filter(EnvFilter::from_default_env()).init();
}
