use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{Disks, System};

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

impl serde::Serialize for HealthMetrics {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut state = serializer.serialize_struct("HealthMetrics", 8)?;
        state.serialize_field("hostname", &self.hostname)?;
        state.serialize_field("os_version", &self.os_version)?;
        state.serialize_field("system_uptime_seconds", &self.system_uptime_seconds)?;
        state.serialize_field("app_uptime_seconds", &self.app_uptime_seconds)?;
        state.serialize_field("cpu_usage_percent", &self.cpu_usage_percent)?;
        state.serialize_field("memory_used_mb", &self.memory_used_mb)?;
        state.serialize_field("memory_total_mb", &self.memory_total_mb)?;
        state.serialize_field("disks", &self.disks)?;
        state.end()
    }
}

impl serde::Serialize for DiskInfo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut state = serializer.serialize_struct("DiskInfo", 3)?;
        state.serialize_field("mount_point", &self.mount_point)?;
        state.serialize_field("available_gb", &self.available_gb)?;
        state.serialize_field("total_gb", &self.total_gb)?;
        state.end()
    }
}