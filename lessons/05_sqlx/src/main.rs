/*
use std::env;

use anyhow::Result;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("Connected to Postgres successfully!");

    pool.close().await;

    Ok(())
}
*/

// =============================================

use std::env;

use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
// use uuid::Uuid;

// #[derive(Debug, sqlx::FromRow)]
// struct Job {
//     id: Uuid,
//     job_type: String,
//     status: String,
// }

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // INSERT a job
    sqlx::query("INSERT INTO jobs (job_type, payload) VALUES ($1, $2)")
        .bind("email")
        .bind(serde_json::json!({ "to": "test@example.com" }))
        .execute(&pool)
        .await?;

    println!("Job inserted!");

    // SELECT jobs back
    // let jobs: Vec<Job> = sqlx::query_as("SELECT id, job_type, status FROM jobs")
    //     .fetch_all(&pool)
    //     .await?;
    let jobs = sqlx::query!("SELECT id, job_type, status FROM jobs")
        .fetch_all(&pool)
        .await?;

    for job in &jobs {
        println!("{} - {} - {}", job.id, job.job_type, job.status);
    }

    pool.close().await;
    Ok(())
}
