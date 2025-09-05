mod database;
mod error;
mod handlers;
mod middleware;
mod models;
mod routes;
mod services;

use axum::{Router, routing::get};
use dotenvy;
use services::{CategoryService, PostService, TagService};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "blog_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 加载环境变量
    dotenvy::dotenv().ok();

    let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("Invalid port number");

    tracing::info!("Starting blog API server on {}:{}", host, port);

    // 创建数据库连接池
    let pool = database::create_database_pool().await?;

    // 运行数据库迁移
    database::run_migrations(&pool).await?;

    // 创建服务实例
    let post_service = Arc::new(PostService::new(pool.clone()));
    let category_service = Arc::new(CategoryService::new(pool.clone()));
    let tag_service = Arc::new(TagService::new(pool));

    // 配置CORS
    let cors_origins = std::env::var("CORS_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000,http://localhost:5173".to_string());

    let cors = CorsLayer::new()
        .allow_origin(
            cors_origins
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>(),
        )
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any);

    // 创建应用路由
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .nest(
            "/api",
            routes::create_routes(post_service, category_service, tag_service),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // 启动服务器
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", host, port)).await?;
    tracing::info!("Server listening on {}:{}", host, port);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Blog API - Rust + Axum + PostgreSQL"
}

async fn health_check() -> &'static str {
    "OK"
}
