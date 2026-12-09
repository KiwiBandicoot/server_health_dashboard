mod metrics;

use axum::{extract::State, response::Html, routing::get, Json, Router};
use metrics::{collect_metrics, AppState, HealthMetrics, SharedState};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::System;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut sys = System::new_all();
    sys.refresh_cpu_usage();

    let shared_state: SharedState = Arc::new(AppState {
        sys: Mutex::new(sys),
        start_time: Instant::now(),
    });

    let app = Router::new()
        .route("/", get(serve_dashboard))
        .route("/api/health", get(api_health))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Dashboard live at http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn serve_dashboard() -> Html<String> {
    #[cfg(debug_assertions)]
    let html = std::fs::read_to_string("src/index.html")
        .unwrap_or_else(|_| "<h1>Error: Could not read src/index.html</h1>".to_string());

    #[cfg(not(debug_assertions))]
    let html = include_str!("index.html").to_string();

    Html(html)
}

async fn api_health(State(state): State<SharedState>) -> Json<HealthMetrics> {
    Json(collect_metrics(&state))
}