use std::env;
use std::num::NonZeroUsize;
use std::thread;

/// 优先读取环境变量指定的线程/核心数（例如 `APP_WORKER_THREADS` 或 `WORKER_THREADS`），
/// 未设置或解析失败时回退到真实可用核心数（cgroup 配额 / 逻辑核心数）。
pub fn resolve_worker_threads(env_keys: &[&str]) -> usize {
    for key in env_keys {
        if let Ok(val) = env::var(key)
            && let Ok(parsed) = val.trim().parse::<usize>()
            && parsed > 0
        {
            return parsed;
        }
    }

    effective_cores()
}

/// 获取逻辑 CPU 核心数（至少返回 1）
pub fn logical_cores() -> usize {
    thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(1)
}

/// 获取真实可用 CPU 核心数（优先考虑容器配额，否则回退到逻辑核心数）
pub fn effective_cores() -> usize {
    let cores = logical_cores();

    #[cfg(target_os = "linux")]
    if let Some(quota_cores) = read_cgroup_quota_cores() {
        return quota_cores.max(1).min(cores.max(1));
    }

    cores
}

#[cfg(target_os = "linux")]
fn read_cgroup_quota_cores() -> Option<usize> {
    if let Ok(content) = std::fs::read_to_string("/sys/fs/cgroup/cpu.max") {
        let mut parts = content.split_whitespace();
        let quota_str = parts.next()?;
        let period_str = parts.next()?;
        if quota_str != "max"
            && let (Ok(quota), Ok(period)) = (quota_str.parse::<f64>(), period_str.parse::<f64>())
            && quota > 0.0
            && period > 0.0
        {
            return Some((quota / period).ceil() as usize);
        }
    }

    if let (Ok(quota_raw), Ok(period_raw)) = (
        std::fs::read_to_string("/sys/fs/cgroup/cpu/cpu.cfs_quota_us"),
        std::fs::read_to_string("/sys/fs/cgroup/cpu/cpu.cfs_period_us"),
    ) && let (Ok(quota), Ok(period)) = (
        quota_raw.trim().parse::<f64>(),
        period_raw.trim().parse::<f64>(),
    ) && quota > 0.0
        && period > 0.0
    {
        return Some((quota / period).ceil() as usize);
    }

    None
}