use anyhow::Result;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::env;

pub async fn create_database_pool() -> Result<PgPool> {
    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgresql://blog_user:blog_password@localhost:5432/blog_db".to_string()
    });

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(_pool: &PgPool) -> Result<()> {
    // 跳过迁移，使用外部SQL文件
    // sqlx::migrate!("./migrations")
    //     .run(pool)
    //     .await?;

    Ok(())
}
