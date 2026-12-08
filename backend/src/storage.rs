//! 模型存储目录：按磁盘性能自动选默认位置，可自定义与迁移。
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct Cfg { pub models_dir: String }

fn cfg_path() -> PathBuf { crate::paths::config("storage.json") }

pub fn load() -> Cfg {
    std::fs::read_to_string(cfg_path()).ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Cfg { models_dir: "/data/models-moestrata".into() })
}

pub fn save(c: &Cfg) -> std::io::Result<()> {
    let p = cfg_path();
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(p, serde_json::to_string_pretty(c).unwrap_or_default())
}

pub fn models_dir() -> PathBuf {
    // 安装包/外壳可用 MOESTRATA_MODELS_DIR 指定（Windows 默认指向安装目录\models）
    if let Ok(v) = std::env::var("MOESTRATA_MODELS_DIR") {
        if !v.trim().is_empty() {
            let p = PathBuf::from(v);
            let _ = std::fs::create_dir_all(&p);
            return p;
        }
    }
    let p = PathBuf::from(load().models_dir);
    let _ = std::fs::create_dir_all(&p);
    p
}

/// 列出候选盘：设备、挂载点、文件系统、类型、可用空间、是否 NVMe、评分
pub fn candidates() -> Value {
    let out = std::process::Command::new("sh").arg("-c")
        .arg("lsblk -J -b -o NAME,ROTA,TYPE,SIZE,FSTYPE,MOUNTPOINT,MODEL 2>/dev/null").output();
    let mut disks = vec![];
    if let Ok(o) = out {
        if let Ok(j) = serde_json::from_slice::<Value>(&o.stdout) {
            fn walk(node: &Value, rota: Option<bool>, model: &str, disks: &mut Vec<Value>) {
                let kids = node["children"].as_array();
                let name = node["name"].as_str().unwrap_or("");
                let ty = node["type"].as_str().unwrap_or("");
                let mount = node["mountpoint"].as_str().unwrap_or("");
                let fstype = node["fstype"].as_str().unwrap_or("");
                let size = node["size"].as_u64().unwrap_or(0);
                let r = node["rota"].as_bool().or(rota);
                let md = node["model"].as_str().unwrap_or(model);
                if !mount.is_empty() && (ty == "part" || ty == "disk") {
                    let avail = df_avail(mount);
                    let nvme = name.starts_with("nvme");
                    let mut score = 0.0;
                    if nvme { score += 60.0; }
                    if r == Some(false) && !nvme { score += 25.0; }  // SATA SSD
                    if r == Some(true) { score -= 30.0; }            // HDD
                    score += (avail as f64 / 1e12).min(4.0) * 5.0;    // 容量加分（最多 20）
                    disks.push(json!({
                        "device": name, "mount": mount, "fstype": fstype, "size": size,
                        "free": avail, "rotational": r, "nvme": nvme, "model": md.trim(),
                        "score": (score * 10.0).round() / 10.0,
                        "path": format!("{}/models-moestrata", mount.trim_end_matches('/'))
                    }));
                }
                if let Some(ch) = kids { for k in ch { walk(k, r, md, disks); } }
            }
            if let Some(bs) = j["blockdevices"].as_array() { for b in bs { walk(b, None, "", &mut disks); } }
        }
    }
    disks.retain(|d| d["free"].as_u64().unwrap_or(0) > 20 * 1024 * 1024 * 1024);
    disks.sort_by(|a, b| b["score"].as_f64().unwrap_or(0.0).partial_cmp(&a["score"].as_f64().unwrap_or(0.0)).unwrap());
    let cur = load().models_dir;
    json!({"ok": true, "models_dir": cur, "candidates": disks})
}

fn df_avail(mount: &str) -> u64 {
    let out = std::process::Command::new("df").args(["-B1", "--output=avail", mount]).output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout);
        if let Some(line) = s.lines().nth(1) { return line.trim().parse().unwrap_or(0); }
    }
    0
}

pub fn ensure_dir(p: &str) -> Result<(), String> {
    if !Path::new(p).is_absolute() { return Err("要绝对路径".into()); }
    std::fs::create_dir_all(p).map_err(|e| e.to_string())
}

/// 迁移文件/目录到新存储根，后台执行（mv 同盘秒级，跨盘走 rsync）
pub fn move_path(src: &str, dst_root: &str) -> Result<String, String> {
    let s = Path::new(src);
    if !s.exists() { return Err("源不存在".into()); }
    let name = s.file_name().ok_or("源没有文件名")?.to_string_lossy().to_string();
    let dst_dir = Path::new(dst_root);
    std::fs::create_dir_all(dst_dir).map_err(|e| e.to_string())?;
    let dst = dst_dir.join(&name);
    let log = "/data/models-moestrata-move.log".to_string();
    let script = format!(
        "( if [ -d '{src}' ]; then cp -a '{src}/.' '{dst}/' && rm -rf '{src}'; else mv -f '{src}' '{dst}'; fi ) >> {log} 2>&1",
        src = src, dst = dst.display(), log = log);
    std::process::Command::new("sh").arg("-c").arg(script).spawn().map_err(|e| e.to_string())?;
    Ok(dst.display().to_string())
}


/// 找出某个路径属于哪个挂载点
pub fn mount_of(p: &str) -> String {
    let out = std::process::Command::new("sh").arg("-c")
        .arg(format!("df -P '{}' | awk 'NR==2{{print $6}}'", p.replace("'", ""))).output();
    if let Ok(o) = out { let s = String::from_utf8_lossy(&o.stdout).trim().to_string(); if !s.is_empty() { return s; } }
    "/".into()
}

pub fn usage(dir: &str) -> (u64, u64) {
    let out = std::process::Command::new("sh").arg("-c")
        .arg(format!("df -B1 --output=used,avail '{}' | tail -1", dir.replace("'", ""))).output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout);
        let mut it = s.split_whitespace();
        let u: u64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let a: u64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        return (u, a);
    }
    (0, 0)
}
