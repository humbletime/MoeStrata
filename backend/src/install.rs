//! 引擎安装/更新：解包 → 备份 → 替换 bin。全部用系统 tar/unzip，失败不破坏旧版本。

use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, process::Command};

fn cfg_path() -> PathBuf { crate::paths::config("engines.json") }

pub fn engines_root() -> PathBuf {
    let root = fs::read_to_string(cfg_path()).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["root"].as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| crate::paths::home().join("engines").to_string_lossy().to_string());
    PathBuf::from(root)
}

/// 引擎目录信息：路径、占用、里面有哪些引擎
pub fn storage_info() -> Value {
    let root = engines_root();
    let mut names = vec![];
    let mut bytes = 0u64;
    if let Ok(rd) = fs::read_dir(&root) {
        for e in rd.flatten() {
            if e.path().is_dir() { names.push(e.file_name().to_string_lossy().to_string()); }
        }
    }
    if let Ok(o) = Command::new("du").arg("-sb").arg(&root).output() {
        let s = String::from_utf8_lossy(&o.stdout);
        bytes = s.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0);
    }
    json!({"ok": true, "root": root.to_string_lossy(), "bytes": bytes, "engines": names})
}

/// 迁移引擎目录：先复制到新位置，成功后删旧目录并写配置。
pub fn set_root(new_root: &str) -> Value {
    let newp = PathBuf::from(new_root);
    let old = engines_root();
    if new_root.trim().is_empty() { return json!({"ok": false, "say": "缺目录"}); }
    if !new_root.starts_with("/data/") { return json!({"ok": false, "say": "建议放在 /data 下"}); }
    if newp == old { return json!({"ok": true, "say": "目录没有变化", "root": new_root}); }
    if let Err(e) = fs::create_dir_all(&newp) { return json!({"ok": false, "say": format!("建目录失败：{e}")}); }
    if old.exists() {
        let out = Command::new("sh").arg("-c")
            .arg(format!("cp -a '{}'/. '{}'/ 2>&1", old.display(), newp.display()))
            .output();
        match out {
            Ok(o) if o.status.success() => {
                let _ = fs::remove_dir_all(&old);
            }
            Ok(o) => return json!({"ok": false, "say": format!("复制失败：{}", String::from_utf8_lossy(&o.stdout).chars().take(300).collect::<String>())}),
            Err(e) => return json!({"ok": false, "say": format!("复制失败：{e}")}),
        }
    }
    if let Some(d) = cfg_path().parent() { let _ = fs::create_dir_all(d); }
    let _ = fs::write(cfg_path(), serde_json::to_string_pretty(&json!({"root": new_root})).unwrap_or_default());
    json!({"ok": true, "root": new_root, "say": "引擎目录已迁移"})
}

fn status_path(engine: &str) -> PathBuf {
    crate::paths::home().join("run").join(format!("install-{engine}.json"))
}

pub fn set_phase(engine: &str, phase: &str, pct: u32, say: &str) {
    write_status(engine, phase, pct, say);
}

pub fn status(engine: &str) -> Value {
    fs::read_to_string(status_path(engine)).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or_else(|| json!({"phase":"idle","pct":0}))
}

fn write_status(engine: &str, phase: &str, pct: u32, say: &str) {
    let p = status_path(engine);
    if let Some(d) = p.parent() { let _ = fs::create_dir_all(d); }
    let _ = fs::write(p, json!({"phase": phase, "pct": pct, "say": say, "engine": engine,
        "at": now_stamp()}).to_string());
}

pub fn queued(engine: &str) {
    write_status(engine, "queued", 1, "排队中");
}

pub fn install(engine: &str, file: &str) -> Value {
    write_status(engine, "preparing", 5, "准备解包");
    let src = engines_root().join(engine).join(file);
    if !src.is_file() {
        return json!({"ok": false, "say": format!("找不到下载的文件：{}", src.display())});
    }
    let dest = engines_root().join(engine).join("current");
    let stage = engines_root().join(engine).join("stage");
    let _ = fs::remove_dir_all(&stage);
    if fs::create_dir_all(&stage).is_err() {
        write_status(engine, "failed", 0, "建解包目录失败");
        return json!({"ok": false, "say": "建解包目录失败"});
    }
    write_status(engine, "extracting", 15, "解包中");
    let name = file.to_lowercase();
    let out = if name.ends_with(".zip") {
        Command::new("unzip").arg("-o").arg("-q").arg(&src).arg("-d").arg(&stage).output()
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        Command::new("tar").arg("-xzf").arg(&src).arg("-C").arg(&stage).output()
    } else if name.ends_with(".tar.bz2") || name.ends_with(".tbz2") {
        Command::new("tar").arg("-xjf").arg(&src).arg("-C").arg(&stage).output()
    } else if name.ends_with(".tar") {
        Command::new("tar").arg("-xf").arg(&src).arg("-C").arg(&stage).output()
    } else {
        return json!({"ok": false, "say": "只支持 zip / tar.gz / tar.bz2 / tar"});
    };
    let Ok(res) = out else {
        write_status(engine, "failed", 0, "解包工具不可用");
        return json!({"ok": false, "say": "解包工具不可用（需要 tar/unzip）"});
    };
    if !res.status.success() {
        let say = format!("解包失败：{}", String::from_utf8_lossy(&res.stderr));
        write_status(engine, "failed", 0, &say);
        return json!({"ok": false, "say": say});
    }
    write_status(engine, "installing", 70, "替换旧版本");
    // 有些包多套一层目录：把唯一子目录提上来
    let mut root = stage.clone();
    if let Ok(rd) = fs::read_dir(&root) {
        let entries: Vec<_> = rd.filter_map(|e| e.ok()).collect();
        if entries.len() == 1 && entries[0].path().is_dir() {
            root = entries[0].path();
        }
    }
    let backup = engines_root().join(engine).join(format!("current.bak-{}", now_stamp()));
    if dest.exists() {
        let _ = fs::rename(&dest, &backup);
    }
    if let Err(e) = fs::rename(&root, &dest) {
        if backup.exists() { let _ = fs::rename(&backup, &dest); }
        let say = format!("替换失败，已回滚：{e}");
        write_status(engine, "failed", 0, &say);
        return json!({"ok": false, "say": say});
    }
    let _ = fs::remove_dir_all(&stage);
    // 找可执行文件做提示
    let mut bins: Vec<String> = vec![];
    if let Ok(rd) = fs::read_dir(&dest) {
        for e in rd.flatten() {
            let p = e.path();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if p.is_file() {
                    if let Ok(m) = p.metadata() {
                        if m.permissions().mode() & 0o111 != 0 {
                            bins.push(p.file_name().unwrap_or_default().to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
    }
    write_status(engine, "done", 100, "安装/更新完成");
    // 记录这个引擎当前是从哪个安装包装上的，安装包列表里好标“已安装”
    let _ = fs::write(engines_root().join(engine).join("installed.json"),
        json!({"file": file, "at": now_stamp()}).to_string());
    json!({"ok": true, "dir": dest.to_string_lossy(), "backup": if backup.exists() { backup.to_string_lossy().to_string() } else { String::new() },
           "bins": bins, "say": "已解包并替换 current/，旧版本在同目录 current.bak-*"})
}

fn now_stamp() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    format!("{t}")
}

pub fn list_installed(engine: &str) -> Value {
    let dir = engines_root().join(engine);
    let mut files = vec![];
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                files.push(json!({"name": p.file_name().unwrap_or_default().to_string_lossy(),
                                  "bytes": p.metadata().map(|m| m.len()).unwrap_or(0)}));
            }
        }
    }
    let cur = dir.join("current");
    json!({"ok": true, "dir": dir.to_string_lossy(), "files": files, "installed": cur.exists(),
           "current": if cur.exists() { cur.to_string_lossy().to_string() } else { String::new() }})
}

#[allow(dead_code)]
fn _p(_: &Path) {}
