use serde::Serialize;
use std::path::Path;
use sysinfo::{Disks, System, MINIMUM_CPU_UPDATE_INTERVAL};

#[derive(Serialize)]
pub struct SystemDoJson {
    pub cpu: i32,
    pub ram_uzyte_gb: u64,
    pub ram_total_gb: u64,
    pub uptime_min: u64,
}

pub fn pobierz_system() -> SystemDoJson {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_cpu_usage();

    SystemDoJson {
        cpu: sys.global_cpu_usage().round() as i32,
        ram_uzyte_gb: sys.used_memory() / (1024 * 1024 * 1024),
        ram_total_gb: sys.total_memory() / (1024 * 1024 * 1024),
        uptime_min: System::uptime() / 60,
    }
}