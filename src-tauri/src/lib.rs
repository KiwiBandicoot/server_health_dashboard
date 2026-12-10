mod metrics;

use metrics::{collect_metrics, AppState, HealthMetrics, SharedState};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::System;
use tauri::State;

#[tauri::command]
fn get_health(state: State<'_, SharedState>) -> HealthMetrics {
    collect_metrics(&state)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut sys = System::new_all();
    sys.refresh_cpu_usage();

    let shared_state: SharedState = Arc::new(AppState {
        sys: Mutex::new(sys),
        start_time: Instant::now(),
    });

    tauri::Builder::default()
        .manage(shared_state)
        .invoke_handler(tauri::generate_handler![get_health])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}