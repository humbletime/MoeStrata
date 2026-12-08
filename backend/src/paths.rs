//! 跨平台数据目录：优先 MOESTRATA_HOME，其次各平台默认位置。
use std::path::PathBuf;

pub fn home() -> PathBuf {
    if let Ok(v) = std::env::var("MOESTRATA_HOME") {
        if !v.trim().is_empty() { return PathBuf::from(v); }
    }
    #[cfg(target_os = "linux")]
    {
        // 兼容已有安装
        let legacy = PathBuf::from("/data/apps/moestrata");
        if legacy.is_dir() { return legacy; }
        return base().join("moestrata");
    }
    #[cfg(target_os = "macos")]
    { return base().join("MoeStrata"); }
    #[cfg(target_os = "windows")]
    { return base().join("MoeStrata"); }
    #[allow(unreachable_code)]
    base().join("moestrata")
}

fn base() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(p) = std::env::var("APPDATA") { if !p.is_empty() { return PathBuf::from(p); } }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(h) = std::env::var("HOME") {
            if !h.is_empty() { return PathBuf::from(h).join("Library").join("Application Support"); }
        }
    }
    if let Ok(h) = std::env::var("HOME") {
        if !h.is_empty() { return PathBuf::from(h).join(".local").join("share"); }
    }
    std::env::temp_dir()
}

pub fn config(name: &str) -> PathBuf { home().join("config").join(name) }
pub fn sub(name: &str) -> PathBuf { home().join(name) }
