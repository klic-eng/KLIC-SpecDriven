//! 시스템 리소스 API 핸들러
//!
//! fulfills: G-SFR-SYS-001, G-SFR-SYS-002

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::Serialize;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::Instant;

use super::super::cache::ApiCache;

#[derive(Debug, Clone, Serialize)]
pub struct SystemResourcesResponse {
    pub cpu_percent: f32,
    pub memory_percent: f32,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub network_mbps: f64,
    pub uptime_seconds: u64,
    pub response_time_ms: f64,
}

pub async fn system_resources_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<SystemResourcesResponse>, StatusCode> {
    let response = collect_system_resources();
    Ok(Json(response))
}

fn collect_system_resources() -> SystemResourcesResponse {
    static STARTED_AT: OnceLock<Instant> = OnceLock::new();
    let started_at = STARTED_AT.get_or_init(Instant::now);
    let (memory_used_mb, memory_total_mb, memory_percent) = memory_usage();

    SystemResourcesResponse {
        cpu_percent: cpu_usage_estimate(),
        memory_percent,
        memory_used_mb,
        memory_total_mb,
        network_mbps: 0.0,
        uptime_seconds: started_at.elapsed().as_secs(),
        response_time_ms: 1.0,
    }
}

fn cpu_usage_estimate() -> f32 {
    #[cfg(target_os = "macos")]
    {
        let load = command_stdout("sysctl", &["-n", "vm.loadavg"])
            .and_then(|s| {
                s.split_whitespace()
                    .find_map(|part| part.trim_matches('{').parse::<f32>().ok())
            })
            .unwrap_or(0.0);
        let cpus = command_stdout("sysctl", &["-n", "hw.ncpu"])
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(1.0)
            .max(1.0);
        return ((load / cpus) * 100.0).clamp(0.0, 100.0);
    }

    #[cfg(target_os = "linux")]
    {
        let load = std::fs::read_to_string("/proc/loadavg")
            .ok()
            .and_then(|s| s.split_whitespace().next()?.parse::<f32>().ok())
            .unwrap_or(0.0);
        let cpus = std::thread::available_parallelism()
            .map(|n| n.get() as f32)
            .unwrap_or(1.0)
            .max(1.0);
        return ((load / cpus) * 100.0).clamp(0.0, 100.0);
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        0.0
    }
}

fn memory_usage() -> (u64, u64, f32) {
    #[cfg(target_os = "macos")]
    {
        let total_bytes = command_stdout("sysctl", &["-n", "hw.memsize"])
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        let vm_stat = command_stdout("vm_stat", &[]).unwrap_or_default();
        let page_size = vm_stat
            .lines()
            .next()
            .and_then(|line| {
                line.split_whitespace()
                    .find_map(|part| part.trim_end_matches('.').parse::<u64>().ok())
            })
            .unwrap_or(4096);
        let pages = |label: &str| -> u64 {
            vm_stat
                .lines()
                .find(|line| line.starts_with(label))
                .and_then(|line| line.split(':').nth(1))
                .map(|v| v.trim().trim_end_matches('.').replace('.', ""))
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
        };
        let used_pages = pages("Pages active")
            + pages("Pages wired down")
            + pages("Pages occupied by compressor");
        return memory_tuple(used_pages.saturating_mul(page_size), total_bytes);
    }

    #[cfg(target_os = "linux")]
    {
        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let kb = |label: &str| -> u64 {
            meminfo
                .lines()
                .find(|line| line.starts_with(label))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
        };
        let total = kb("MemTotal:").saturating_mul(1024);
        let available = kb("MemAvailable:").saturating_mul(1024);
        return memory_tuple(total.saturating_sub(available), total);
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        (0, 0, 0.0)
    }
}

fn memory_tuple(used_bytes: u64, total_bytes: u64) -> (u64, u64, f32) {
    let used_mb = used_bytes / 1024 / 1024;
    let total_mb = total_bytes / 1024 / 1024;
    let percent = if total_bytes > 0 {
        ((used_bytes as f64 / total_bytes as f64) * 100.0) as f32
    } else {
        0.0
    };
    (used_mb, total_mb, percent.clamp(0.0, 100.0))
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn command_stdout(program: &str, args: &[&str]) -> Option<String> {
    std::process::Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_resources_serializes() {
        let response = collect_system_resources();
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("cpu_percent"));
        assert!(json.contains("memory_percent"));
        assert!(json.contains("network_mbps"));
    }

    #[test]
    fn test_no_sensitive_fields() {
        let response = collect_system_resources();
        let json = serde_json::to_string(&response).unwrap();
        let forbidden = ["hostname", "ip", "mac", "processes", "env_vars", "paths"];
        for field in &forbidden {
            assert!(
                !json.contains(field),
                "Sensitive field '{}' found in response",
                field
            );
        }
    }

    #[test]
    fn test_all_required_fields_present() {
        let response = collect_system_resources();
        let json = serde_json::to_string(&response).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        let required = [
            "cpu_percent",
            "memory_percent",
            "memory_used_mb",
            "memory_total_mb",
            "network_mbps",
            "uptime_seconds",
            "response_time_ms",
        ];
        for field in &required {
            assert!(parsed.get(field).is_some(), "Missing field: {}", field);
        }
    }

    #[test]
    fn test_memory_tuple_percent() {
        let (used, total, percent) = memory_tuple(512 * 1024 * 1024, 1024 * 1024 * 1024);
        assert_eq!(used, 512);
        assert_eq!(total, 1024);
        assert_eq!(percent, 50.0);
    }
}
