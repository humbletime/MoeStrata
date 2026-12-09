//! 引擎适配：把「实例配置」变成真正的启动命令 / basalt 配置。
//! 这里是旧启动器 launcher/basalt.py + procs.py 的 Rust 版：
//! basalt 走 config version 2（models[] / engine / server 三段），llama.cpp 走命令行。

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};



#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub engine: String,
    #[serde(default)] pub url: String,
    #[serde(default)] pub cmd: String,
    #[serde(default)] pub args: Vec<String>,
    #[serde(default, alias = "model")] pub model_file: String,
    #[serde(default)] pub port: u16,
    #[serde(default)] pub ctx: u64,
    #[serde(default)] pub max_tokens: u64,
    #[serde(default)] pub gpu: String,
    #[serde(default)] pub gpu_mode: String,
    #[serde(default)] pub kv: String,
    #[serde(default)] pub ncmoe: i64,
    #[serde(default)] pub batch: u64,
    #[serde(default)] pub ubatch: u64,
    #[serde(default)] pub threads: u64,
    #[serde(default)] pub flash_attn: bool,
    #[serde(default)] pub thinking: bool,
    #[serde(default)] pub vision: String,
    #[serde(default)] pub memory_table: String,
    #[serde(default)] pub resident_gib: u64,
    #[serde(default)] pub ram_keep_gib: u64,
    #[serde(default)] pub extra: Vec<String>,
}

impl Default for Instance {
    fn default() -> Self {
        Instance { id: String::new(), name: String::new(), engine: "basalt".into(), url: String::new(),
            cmd: String::new(), args: vec![], model_file: String::new(), port: 0, ctx: 0, max_tokens: 0,
            gpu: "gpu0".into(), gpu_mode: "peer".into(), kv: "int8".into(), ncmoe: -1, batch: 2048,
            ubatch: 512, threads: 0, flash_attn: true, thinking: true, vision: "off".into(),
            memory_table: "auto".into(), resident_gib: 0, ram_keep_gib: 0, extra: vec![] }
    }
}

fn gpu_ids(gpu: &str, mode: &str) -> (String, String) {
    match gpu {
        "gpu0" => ("0".into(), "peer".into()),
        "gpu1" => ("1".into(), "peer".into()),
        "dual" => ("0,1".into(), if mode.is_empty() { "peer".into() } else { mode.into() }),
        other => (other.trim_start_matches("gpu").to_string(), "peer".into()),
    }
}

/// basalt：生成 config version 2 文件，返回路径。
pub fn basalt_config(inst: &Instance) -> Result<PathBuf, String> {
    if inst.model_file.is_empty() { return Err("basalt 实例缺少 model_file".into()); }
    let port = if inst.port == 0 { 8081 } else { inst.port };
    let (gpus, mode) = gpu_ids(&inst.gpu, &inst.gpu_mode);
    // 单卡不能带 gpu-mode（peer/split/tensor 都要求 ≥2 卡），否则引擎直接报错退出
    let single = !gpus.contains(',') && !gpus.contains(' ');
    let kv = if inst.kv.is_empty() { "int8" } else { inst.kv.as_str() };
    let ctx = if inst.ctx == 0 { 32768 } else { inst.ctx };
    let mut engine = json!({
        "kv": kv,
        "max-context": ctx,
        "vram-reserve-mib": 900,
        "resident-experts": true,
        "conversation-cache-mib": 4096,
        "conversation-cache-slots": 6,
        "conversation-cache-disk-mib": 24576,
        "prompt-cache-every": 16384,
        "conversation-cache-recheck": true,
        "fit-max-tokens": true,
    });
    if inst.resident_gib > 0 { engine["resident-budget-gib"] = json!(inst.resident_gib); }
    if inst.ram_keep_gib > 0 { engine["ram-reserve-mib"] = json!(inst.ram_keep_gib * 1024); }
    if !inst.vision.is_empty() && inst.vision != "off" { engine["vision"] = json!(inst.vision); }

    let mut cfg = json!({
        "version": 2,
        "models": [{
            "model": inst.model_file,
            "gpu": gpus,
            "kv": kv,
            "max-context": ctx,
            "vision": if inst.vision.is_empty() { "off" } else { inst.vision.as_str() },
        }],
        "engine": engine,
        "server": { "host": "127.0.0.1", "port": port, "cors-origin": "*" },
    });
    if !single && !mode.is_empty() {
        if let Some(m0) = cfg["models"].as_array().and_then(|a| a.get(0)).cloned() {
            let mut m0 = m0;
            m0["gpu-mode"] = json!(mode);
            cfg["models"] = json!([m0]);
        }
    }
    let dir = crate::paths::home().join("run");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("basalt_config.{}.json", inst.id));
    fs::write(&path, serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok(path)
}

/// 生成最终要 spawn 的 argv（不含程序名）。
pub fn build(inst: &Instance) -> Result<(String, Vec<String>), String> {
    match inst.engine.as_str() {
        "basalt" => {
            let cfg = basalt_config(inst)?;
            let managed_p = crate::paths::home().join("engines/basalt/current/bin/basalt");
            let managed = managed_p.to_string_lossy().to_string();
            let managed = managed.as_str();
            let bin = if std::path::Path::new(managed).is_file() {
                managed.to_string()
            } else {
                std::env::var("MOESTRATA_BASALT").unwrap_or_else(|_| "/data/apps/basalt/bin/basalt".into())
            };
            let mut args = vec!["serve".to_string(), "--config".to_string(), cfg.to_string_lossy().to_string()];
            args.push("--reasoning-effort".into());
            args.push(if inst.thinking { "medium".into() } else { "none".into() });
            args.extend(inst.extra.clone());
            Ok((bin, args))
        }
        "prism" => {
            // PrismML 的 llama.cpp 分支：支持 qwen35 三元/PQ2 + 内置 MTP 草稿
            let bin = std::env::var("MOESTRATA_PRISM").unwrap_or_else(|_| "/data/opt/llama-prism/llama-server".into());
            let port = if inst.port == 0 { 8092 } else { inst.port };
            let mut a: Vec<String> = vec![
                "-m".into(), inst.model_file.clone(),
                "-c".into(), (if inst.ctx == 0 { 16384 } else { inst.ctx }).to_string(),
                "--host".into(), "127.0.0.1".into(),
                "--port".into(), port.to_string(),
                "--jinja".into(), "--metrics".into(),
            ];
            if inst.model_file.contains("-mtp") { a.push("--spec-type".into()); a.push("draft-mtp".into()); }
            if inst.flash_attn { a.push("-fa".into()); a.push("on".into()); }
            if inst.ncmoe >= 0 { a.push("-ncmoe".into()); a.push(inst.ncmoe.to_string()); }
            else { a.push("-ngl".into()); a.push("99".into()); }
            if inst.kv == "int8" { a.push("-ctk".into()); a.push("q8_0".into()); a.push("-ctv".into()); a.push("q8_0".into()); }
            else if inst.kv == "q4_0" { a.push("-ctk".into()); a.push("q4_0".into()); a.push("-ctv".into()); a.push("q4_0".into()); }
            if inst.batch > 0 { a.push("-b".into()); a.push(inst.batch.to_string()); }
            if inst.ubatch > 0 { a.push("-ub".into()); a.push(inst.ubatch.to_string()); }
            if inst.threads > 0 { a.push("-t".into()); a.push(inst.threads.to_string()); }
            a.extend(inst.extra.clone());
            Ok((bin, a))
        }
        "llamacpp" => {
            let bin = std::env::var("MOESTRATA_LLAMA").unwrap_or_else(|_| "/data/opt/llama-cpp-giga/build/bin/llama-server".into());
            let port = if inst.port == 0 { 8081 } else { inst.port };
            let mut a: Vec<String> = vec![
                "-m".into(), inst.model_file.clone(),
                "-c".into(), (if inst.ctx == 0 { 32768 } else { inst.ctx }).to_string(),
                "-np".into(), "1".into(),

                "--host".into(), "127.0.0.1".into(),
                "--port".into(), port.to_string(),
                "--jinja".into(), "--metrics".into(),
            ];
            if inst.batch > 0 { a.push("-b".into()); a.push(inst.batch.to_string()); }
            if inst.ubatch > 0 { a.push("-ub".into()); a.push(inst.ubatch.to_string()); }
            if inst.flash_attn { a.push("-fa".into()); a.push("on".into()); }
            if inst.ncmoe >= 0 { a.push("-ncmoe".into()); a.push(inst.ncmoe.to_string()); }
            else { a.push("-ngl".into()); a.push("99".into()); }
            if inst.kv == "int8" { a.push("-ctk".into()); a.push("q8_0".into()); a.push("-ctv".into()); a.push("q8_0".into()); }
            else if inst.kv == "q4_0" { a.push("-ctk".into()); a.push("q4_0".into()); a.push("-ctv".into()); a.push("q4_0".into()); }
            if inst.threads > 0 { a.push("-t".into()); a.push(inst.threads.to_string()); }
            a.extend(inst.args.clone());
            a.extend(inst.extra.clone());
            Ok((bin, a))
        }
        other => Err(format!("暂不支持的引擎：{other}")),
    }
}

pub fn preview(inst: &Instance) -> Value {
    match build(inst) {
        Ok((bin, args)) => json!({"ok": true, "bin": bin, "args": args,
            "cmdline": format!("{} {}", bin, args.join(" "))}),
        Err(e) => json!({"ok": false, "say": e}),
    }
}
