/* PART 1: The simplest possible server

use axum::{Router, routing::get};

async fn hello() -> &'static str {
    "Hello from Axum!"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
*/

// ===========================================================

/* PART 2: JSON, path params, and POST (the stuff that actually matters for RustQueue)

use axum::{
    Json, Router,
    extract::Path,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct JobResponse {
    id: String,
    status: String,
}

#[derive(Deserialize)]
struct CreateJobRequest {
    job_type: String,
}

async fn hello() -> &'static str {
    "Hello from Axum!"
}

async fn create_job(Json(payload): Json<CreateJobRequest>) -> Json<JobResponse> {
    Json(JobResponse {
        id: "fake-id-123".to_string(),
        status: format!("received job_type: {}", payload.job_type),
    })
}

async fn get_job(Path(id): Path<String>) -> Json<JobResponse> {
    Json(JobResponse {
        id,
        status: "pending".to_string(),
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello))
        .route("/jobs", post(create_job))
        .route("/jobs/:id", get(get_job));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
*/

// ==================================================================

/* PART 3: Shared State (this is where Lesson 04 pays off)

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

struct AppState {
    jobs: Mutex<Vec<String>>,
}

#[derive(Deserialize)]
struct CreateJobRequest {
    job_type: String,
}

#[derive(Serialize)]
struct JobResponse {
    status: String,
}

async fn create_job(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateJobRequest>,
) -> Json<JobResponse> {
    let mut jobs = state.jobs.lock().unwrap();
    jobs.push(payload.job_type.clone());

    Json(JobResponse {
        status: format!(
            "job '{}' added, total jobs: {}",
            payload.job_type,
            jobs.len()
        ),
    })
}

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState {
        jobs: Mutex::new(Vec::new()),
    });

    let app = Router::new()
        .route("/jobs", post(create_job))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
*/

// =========================================================

/* PART 4 - SSE (the final piece - this is your Demo Day "wow") */
use axum::{
    Router,
    extract::State,
    response::{Sse, sse::Event},
    routing::get,
};
use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

struct AppState {
    tx: broadcast::Sender<String>,
}

async fn sse_handler(
    State(state): State<Arc<AppState>>,
) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();

    let stream = BroadcastStream::new(rx).map(|msg| {
        let data = msg.unwrap_or_else(|_| "error".to_string());
        Ok(Event::default().data(data))
    });

    Sse::new(stream)
}

async fn trigger(State(state): State<Arc<AppState>>) -> &'static str {
    let _ = state.tx.send("Job Status: processing".to_string());
    "Event sent!"
}

#[tokio::main]
async fn main() {
    let (tx, _rx) = broadcast::channel(16);
    let state = Arc::new(AppState { tx });

    let app = Router::new()
        .route("/events", get(sse_handler))
        .route("/trigger", get(trigger))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
