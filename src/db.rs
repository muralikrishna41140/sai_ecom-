use sqlx::PgPool;
use crate::config::Config;

pub async fn create_connection_pool(config: &Config) -> Result<PgPool, sqlx::Error> {
    let pool = PgPool::connect(&config.database_url).await?;
    
    // Test the connection
    let _: (i64,) = sqlx::query_as("SELECT $1")
        .bind(1_i64)
        .fetch_one(&pool)
        .await?;
    
    println!("Database connection established successfully");
    
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::migrate!("./migrations").run(pool).await?;
    println!("Database migrations completed successfully");
    Ok(())
}
