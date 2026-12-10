use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{Disks, System};

#[derive(Serialize)]
pub struct HealthMetrics {
    pub hostname: String,
    pub os_version: String,
    pub system_uptime_seconds: u64,
    pub app_uptime_seconds: u64,
    pub cpu_usage_percent: f32,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub disks: Vec<DiskInfo>,
}

#[derive(Serialize)]
pub struct DiskInfo {
    pub mount_point: String,
    pub available_gb: u64,
    pub total_gb: u64,
}

pub struct AppState {
    pub sys: Mutex<System>,
    pub start_time: Instant,
}

pub type SharedState = Arc<AppState>;

pub fn collect_metrics(state: &SharedState) -> HealthMetrics {
    let mut sys = state.sys.lock().unwrap();
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let disks = Disks::new_with_refreshed_list()
        .iter()
        .map(|d| DiskInfo {
            mount_point: d.mount_point().to_string_lossy().into_owned(),
            available_gb: d.available_space() / 1_073_741_824,
            total_gb: d.total_space() / 1_073_741_824,
        })
        .collect();

    HealthMetrics {
        hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
        os_version: System::long_os_version().unwrap_or_else(|| "unknown".into()),
        system_uptime_seconds: System::uptime(),
        app_uptime_seconds: state.start_time.elapsed().as_secs(),
        cpu_usage_percent: sys.global_cpu_usage(),
        memory_used_mb: sys.used_memory() / 1_048_576,
        memory_total_mb: sys.total_memory() / 1_048_576,
        disks,
    }
}