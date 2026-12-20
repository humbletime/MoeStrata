//! MoeStrata —— 本地模型部署器 + Agent 对话 + 模型市场 + 推理引擎管理。
//! 单个 axum 进程，前端是静态页面（ui/index.html），后端全部 Rust。

use std::{collections::HashMap, path::PathBuf, process::Stdio, sync::Arc, time::Duration};
use anyhow::Result;
use axum::{
    body::Body,
    extract::{Path as AxPath, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use futures_util::StreamExt;
use tokio::{process::Child, sync::Mutex};

mod advisor;
mod diag;
mod assets;
mod paths;
mod engines;
mod install;
mod system;
mod sessions;
mod convert;
mod storage;
mod tuner;
use engines::Instance;
use tower_http::{cors::CorsLayer, services::ServeDir};

use paths::home as moe_home;

/// 跨平台按偏移写文件（断点续传分块）
pub fn write_at(file: &std::fs::File, buf: &[u8], off: u64) -> std::io::Result<()> {
    #[cfg(unix)]
    { std::os::unix::fs::FileExt::write_at(file, buf, off).map(|_| ()) }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        file.seek_write(buf, off).map(|_| ())
    }
}

// ---------------------------------------------------------------- engines
#[derive(Clone, Serialize)]
struct EngineDef {
    id: &'static str,
    name: &'static str,
    repo: &'static str,
    kind: &'static str,      // 分类：runtime / cache / frontend / plugin
    bin: &'static str,
    platforms: &'static [&'static str],
    accel: &'static [&'static str],
    note: &'static str,
    metric: &'static str,
}

const ENGINES: &[EngineDef] = &[
    // ── 运行时：通用 ──
    EngineDef { id: "llamacpp", name: "llama.cpp", repo: "ggml-org/llama.cpp", kind: "runtime",
        bin: "llama-server", platforms: &["linux","macos","win"], accel: &["cpu","cuda","vulkan","metal","rocm"],
        note: "CPU/GPU 混合推理，GGUF 通吃；ncmoe 分层卸载，-ub 31 是预填拐点", metric: "27B Q4_K_S 40–75 t/s" },
    EngineDef { id: "ollama", name: "Ollama", repo: "ollama/ollama", kind: "runtime",
        bin: "ollama", platforms: &["linux","macos","win"], accel: &["cpu","cuda","metal","rocm"],
        note: "一键下载/启动，Modelfile 管理；底层也是 llama.cpp", metric: "约 14 t/s（M3 Ultra 参考）" },
    EngineDef { id: "basalt", name: "Basalt", repo: "jesdga95/basalt", kind: "runtime",
        bin: "basalt", platforms: &["linux"], accel: &["cuda","nvfp4"],
        note: "显存与内存分档托管，专家缓存 + 草稿预测；需 Blackwell + .basalt 包", metric: "321–363 t/s（双卡 128G）" },
    EngineDef { id: "vllm", name: "vLLM", repo: "vllm-project/vllm", kind: "runtime",
        bin: "vllm", platforms: &["linux"], accel: &["cuda","rocm","tpu"],
        note: "吞吐优先的服务端引擎，PagedAttention；单卡小显存不划算", metric: "" },
    EngineDef { id: "sglang", name: "SGLang", repo: "sgl-project/sglang", kind: "runtime",
        bin: "sglang", platforms: &["linux"], accel: &["cuda","rocm"],
        note: "RadixAttention 前缀复用，适合高并发与结构化生成", metric: "" },
    EngineDef { id: "mlx", name: "MLX / mlx-lm", repo: "ml-explore/mlx", kind: "runtime",
        bin: "mlx_lm.generate", platforms: &["macos"], accel: &["metal"],
        note: "Apple Silicon 原生框架，MLX 量化权重；Mac 上的首选底座", metric: "" },
    EngineDef { id: "ninfer", name: "NInfer", repo: "NVIDIA/ninfer", kind: "runtime",
        bin: "ninfer-serve", platforms: &["linux","win"], accel: &["cuda","nvfp4"],
        note: "社区版覆盖多显卡，KVMem 整合版可省长对话显存；需先把 GGUF 转 NInfer 包", metric: "147.7 t/s（单卡 5090 27B NVFP4）" },
    EngineDef { id: "strata", name: "Strata", repo: "strata-engine/strata", kind: "runtime",
        bin: "strata", platforms: &["linux","win"], accel: &["cuda"],
        note: "热专家留显存、其余交 CPU，让小显存跑大 MoE；配 12GB 卡要 64GB 系统内存", metric: "53.2 t/s（12G 卡 60K 上下文）" },
    EngineDef { id: "ikt", name: "KTransformers", repo: "kvcache-ai/ktransformers", kind: "runtime",
        bin: "ktransformers", platforms: &["linux"], accel: &["cuda","cpu"],
        note: "CPU/GPU 联合计算，配 SGLang-KT 做显卡分担；671B 需 192–256GB 内存", metric: "约 14 t/s（4090 24G + 256G DDR5）" },
    EngineDef { id: "ikllamacpp", name: "ik_llama.cpp", repo: "ikawrakow/ik_llama.cpp", kind: "runtime",
        bin: "llama-server", platforms: &["linux","win"], accel: &["cpu","cuda"],
        note: "强化 CPU 与 NVIDIA 推理，兼容 llama-swap 统一入口", metric: "22.41 / 12.85 t/s（ik / 主线对比）" },
    EngineDef { id: "llamampere", name: "llamAmpere", repo: "AmpereComputing/llama.cpp", kind: "runtime",
        bin: "llama-server", platforms: &["linux","win"], accel: &["cuda","ampere"],
        note: "针对 RTX 30 系（Ampere）优化，按显存容量给运行预设", metric: "104.28 t/s（RTX 3090 27B）" },
    EngineDef { id: "gufo", name: "gufo", repo: "gufo-ai/gufo", kind: "runtime",
        bin: "gufo", platforms: &["linux"], accel: &["rocm","strix-halo"],
        note: "AMD Strix Halo 专项：对话与对话状态复用", metric: "70.56 t/s（Strix Halo 128G）" },
    EngineDef { id: "exo", name: "exo", repo: "exo-explore/exo", kind: "runtime",
        bin: "exo", platforms: &["macos","linux"], accel: &["metal","thunderbolt"],
        note: "MLX 分布式运行，多台 Mac 聚合内存跑超大模型；TBS/RDMA 需配套硬件", metric: "19.5 → 31.9 t/s（4 台 M3 Ultra）" },
    EngineDef { id: "tqllm", name: "tqllm", repo: "turboderp-org/exllamav2", kind: "runtime",
        bin: "tqllm", platforms: &["linux","win"], accel: &["cuda","dfash2"],
        note: "DFlash2 加速生成，内置 TqCache 扩上下文；需匹配主模型的草稿模型", metric: "50.6 → 131 t/s（开/关 DFash2）" },
    EngineDef { id: "edge0", name: "Edge0", repo: "edge0-ai/edge0", kind: "runtime",
        bin: "edge0", platforms: &["macos"], accel: &["metal"],
        note: "配套模型 + 引擎一起优化，减少运行 MoE 的活跃内存", metric: "14.9–17.7 t/s（M4 Pro 24G）" },
    EngineDef { id: "maya", name: "project-maya", repo: "project-maya/maya", kind: "runtime",
        bin: "maya", platforms: &["linux"], accel: &["cuda"],
        note: "权重自动分层到显存/内存/SSD，消费级卡跑大模型", metric: "30+ / 27 t/s（5090 / 3090）" },
    EngineDef { id: "ds4", name: "ds4 / DwarfStar", repo: "dwarfstar/ds4", kind: "runtime",
        bin: "ds4", platforms: &["linux","macos"], accel: &["cpu","ssd-stream"],
        note: "低比特 + SSD 按需加载，降低超大模型的内存需求", metric: "7–8 t/s（M5 Max 128G）" },
    EngineDef { id: "inferrsd", name: "inferrsd", repo: "inferrsd/inferrsd", kind: "runtime",
        bin: "inferrsd", platforms: &["linux","win"], accel: &["cuda","ssd"],
        note: "标准 GGUF + SSD 专家加载，显存不够时把专家放盘", metric: "7.27 t/s（4090 + DeekSeek 671B）" },
    EngineDef { id: "colibri", name: "colibri", repo: "colibri-ai/colibri", kind: "runtime",
        bin: "colibri", platforms: &["linux"], accel: &["cpu","ssd"],
        note: "容量优先：模型从 SSD 读入，压低系统内存占用；冷启动 10–20 s/token", metric: "0.05–0.1 t/s（冷）" },
    EngineDef { id: "mtslx", name: "MTPLX", repo: "mtplx/mtplx", kind: "runtime",
        bin: "mtplx", platforms: &["macos"], accel: &["metal","mtp"],
        note: "利用模型自带多词预测加速生成，需 MTP 头 + 匹配草稿权重", metric: "125.8 t/s（M5 Max）" },
    EngineDef { id: "splash", name: "Splash", repo: "splash-ai/splash", kind: "runtime",
        bin: "splash", platforms: &["macos"], accel: &["metal","dfash2"],
        note: "Metal 内核 + DFlash2 草稿；需 M3+ 与 macOS 26.4+", metric: "92 / 17 t/s（Splash / llama.cpp）" },
    EngineDef { id: "tensorfold", name: "TensorFold", repo: "tensorfold/tensorfold", kind: "runtime",
        bin: "tensorfold", platforms: &["macos"], accel: &["metal","dfash2"],
        note: "DFlash2 多候选验证，单人生成提速；需加载独立草稿模型", metric: "26–27 → 189 t/s" },
    EngineDef { id: "yasakani", name: "YASAKANI", repo: "yasakani/yasakani", kind: "runtime",
        bin: "yasakani", platforms: &["linux","win"], accel: &["cuda"],
        note: "代码编辑专项：批量验证原文片段，需配套 .yskn 模型", metric: "529 / 1241 t/s（写码/编辑）" },
    // ── 缓存 / 加速插件 ──
    EngineDef { id: "kvmem", name: "KVMem", repo: "kvmem/kvmem", kind: "cache",
        bin: "kvmem", platforms: &["linux","win","macos"], accel: &["cuda","metal"],
        note: "长短对话分层缓存：显存 + 系统内存 + SSD；NInfer/llama.cpp/Polystrata 适配", metric: "38.15 t/s（256K 工具历史）" },
    EngineDef { id: "tqcache", name: "TqCache", repo: "turboderp-org/tqcache", kind: "cache",
        bin: "tqcache", platforms: &["linux","win"], accel: &["cuda"],
        note: "把显存放不下的旧对话缓存移到系统内存，扩大可用上下文", metric: "70 t/s（256K 上下文）" },
    EngineDef { id: "splash-cache", name: "Splash 持久缓存", repo: "splash-ai/splash", kind: "cache",
        bin: "", platforms: &["macos"], accel: &["metal","ssd"],
        note: "从 SSD 复用已处理的提示，重启后仍可跨重启保留", metric: "0.282 s 缓存命中首字" },
    EngineDef { id: "rapidmlx", name: "Rapid-MLX", repo: "rapid-mlx/rapid-mlx", kind: "cache",
        bin: "rapid-mlx", platforms: &["macos"], accel: &["metal"],
        note: "复用提示前缀与模型状态，减少多轮工具调用重复计算", metric: "0.49 → 0.19 s 首字" },
    // ── 前端 / 统一入口 ──
    EngineDef { id: "lmstudio", name: "LM Studio", repo: "lmstudio-ai/lms", kind: "frontend",
        bin: "lms", platforms: &["linux","macos","win"], accel: &["cuda","metal","vulkan"],
        note: "图形界面完成下载与聊天，内置 llama.cpp，Mac 可选 MLX", metric: "15–30 t/s（M5 Max 27B Q4）" },
    EngineDef { id: "unsloth", name: "Unsloth Desktop", repo: "unslothai/unsloth", kind: "frontend",
        bin: "", platforms: &["linux","macos","win"], accel: &["cuda","metal"],
        note: "聊天 + 微调一站，可接 Ollama/llama.cpp/vLLM", metric: "约 34 t/s（M3 Ultra）" },
    EngineDef { id: "omlx", name: "oMLX", repo: "omlx/omlx", kind: "frontend",
        bin: "omlx", platforms: &["macos"], accel: &["metal"],
        note: "统一聊天/看图/检索模型，多工具共用服务", metric: "56.6 / 190.2 t/s" },
    EngineDef { id: "llamaswap", name: "llama-swap", repo: "mostlygeek/llama-swap", kind: "frontend",
        bin: "llama-swap", platforms: &["linux","macos","win"], accel: &["cuda","metal","cpu"],
        note: "统一入口 + 模型切换，配 llama-sleep 加速切换", metric: "10.3 → 2.1 s 切换" },
    EngineDef { id: "shimmy", name: "shimmy", repo: "shimmy/shimmy", kind: "frontend",
        bin: "shimmy", platforms: &["linux","macos","win"], accel: &["cuda","metal"],
        note: "单可执行文件提供模型接口，便于脚本与小工具接入", metric: "约 42.5 t/s" },
];

#[derive(Clone, Serialize)]
struct VersionInfo { latest: Option<String>, published: Option<String>, url: Option<String>, checked_at: u64 }

type VerCache = Arc<Mutex<HashMap<String, VersionInfo>>>;

fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() }

async fn which(bin: &str) -> Option<String> {
    let out = tokio::process::Command::new("sh")
        .arg("-c").arg(format!("command -v {bin} 2>/dev/null || true"))
        .output().await.ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

async fn version_of_path(path: &str) -> Option<String> {
    let out = tokio::process::Command::new(path).arg("--version")
        .env("LD_LIBRARY_PATH", "/data/opt/cuda-13.1/usr/local/cuda-13.1/lib64")
        .output().await.ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let e = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let first = if !s.is_empty() { s.lines().next()?.to_string() }
                else if !e.is_empty() { e.lines().next()?.to_string() }
                else { return None };
    if first.contains("unknown argument") || first.contains("error") {
        // basalt 没有 --version，退回 git describe（源码目录就是安装目录）
        let out = tokio::process::Command::new("git")
            .args(["-C", "/data/apps/basalt", "describe", "--tags", "--always"])
            .output().await.ok()?;
        let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return if v.is_empty() { Some(first) } else { Some(format!("git {v}")) };
    }
    Some(first)
}

async fn latest_release(repo: &str, cache: &VerCache) -> VersionInfo {
    {
        let c = cache.lock().await;
        if let Some(v) = c.get(repo) {
            if now().saturating_sub(v.checked_at) < 300 { return v.clone(); }
        }
    }
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(12)).build().unwrap();
    let mut info = VersionInfo { latest: None, published: None, url: None, checked_at: now() };
    // releases.atom 不带 API 限流，拿得到最新 tag 与发布时间
    if let Ok(r) = cli.get(format!("https://github.com/{repo}/releases.atom"))
        .header("User-Agent", "MoeStrata/0.1").send().await
    {
        if let Ok(text) = r.text().await {
            if let Some(i) = text.find("<entry>") {
                let rest = &text[i..];
                let grab = |key: &str| -> Option<String> {
                    let a = rest.find(&format!("<{key}>"))? + key.len() + 2;
                    let b = rest[a..].find(&format!("</{key}>"))? + a;
                    Some(rest[a..b].to_string())
                };
                if let Some(id) = grab("id") {
                    // tag:github.com,2008:Repository/123/v0.5.7 → v0.5.7
                    info.latest = id.rsplit('/').next().map(|s| s.to_string());
                }
                info.published = grab("updated");
                if let Some(l) = grab("link") { info.url = Some(l.trim().to_string()).filter(|s| s.starts_with("http")); }
                if info.url.is_none() {
                    info.url = Some(format!("https://github.com/{repo}/releases"));
                }
            }
        }
    }
    cache.lock().await.insert(repo.to_string(), info.clone());
    info
}

// ---------------------------------------------------------------- instances
fn instances_path() -> PathBuf { paths::home().join("config/instances.json") }

fn load_instances() -> Vec<Instance> {
    std::fs::read_to_string(instances_path()).ok()
        .and_then(|s| serde_json::from_str::<Vec<Instance>>(&s).ok())
        .unwrap_or_else(default_instances)
}

fn default_instances() -> Vec<Instance> {
    vec![
        Instance { id: "qwen38-nvfp4".into(), name: "Qwen3.8-Flash-Next NVFP4 · Basalt 单卡".into(),
            engine: "basalt".into(), url: "http://127.0.0.1:8082".into(),
            model_file: "/data/models-basalt/Qwen3.8-FN-NVFP4-DQ6_K.basalt".into(),
            port: 8082, ctx: 327680, gpu: "gpu0".into(), kv: "int8".into(), thinking: true,
            resident_gib: 64, ..Instance::default() },
        Instance { id: "inkling".into(), name: "Inkling 2 Mini NVFP4 · Basalt".into(),
            engine: "basalt".into(), url: "http://127.0.0.1:8084".into(),
            model_file: "/data/models-basalt/inkling/Inkling-2-Mini-NVFP4-MX8.basalt".into(),
            port: 8084, ctx: 131072, gpu: "gpu0".into(), kv: "fp8".into(), thinking: true,
            ..Instance::default() },
    ]
}

fn save_instances(list: &[Instance]) -> Result<()> {
    std::fs::create_dir_all(instances_path().parent().unwrap())?;
    std::fs::write(instances_path(), serde_json::to_string_pretty(list)?)?;
    Ok(())
}

struct App {
    instances: Mutex<Vec<Instance>>,
    children: Mutex<HashMap<String, Child>>,
    vers: VerCache,
    jobs: assets::Jobs,
    speed: Mutex<HashMap<String, Value>>,
    tune: Mutex<HashMap<String, Value>>,
}

fn client() -> reqwest::Client {
    reqwest::Client::builder().timeout(Duration::from_secs(30)).build().unwrap()
}

async fn health_of(url: &str) -> Value {
    let c = reqwest::Client::builder().timeout(Duration::from_secs(3)).build().unwrap();
    match c.get(format!("{}/health", url.trim_end_matches('/'))).send().await {
        Ok(r) => match r.json::<Value>().await {
            Ok(v) => v,
            Err(_) => json!({"status": "ok"}),
        },
        Err(_) => json!({"status": "down"}),
    }
}

// ---------------------------------------------------------------- handlers

/// 机器事实：GPU 显存、系统内存、当前实例的引擎健康。
fn facts_json() -> Value {
    let mut gpu = json!({"name": "", "vram_mib": 0, "used_mib": 0});
    if let Ok(out) = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=index,name,memory.total,memory.used", "--format=csv,noheader,nounits"])
        .output()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = txt.lines().next() {
            let parts: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
            if parts.len() >= 4 {
                gpu = json!({"name": parts[1], "vram_mib": parts[2].parse::<u64>().unwrap_or(0),
                             "used_mib": parts[3].parse::<u64>().unwrap_or(0)});
            }
        }
    }
    let mut ram_total = 0u64;
    let mut ram_free = 0u64;
    if let Ok(txt) = std::fs::read_to_string("/proc/meminfo") {
        for line in txt.lines() {
            if line.starts_with("MemTotal:") { ram_total = line.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0) / 1048576; }
            if line.starts_with("MemAvailable:") { ram_free = line.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0) / 1048576; }
        }
    }
    json!({"gpu": gpu, "ram": {"total_gib": ram_total, "free_gib": ram_free},
           "host": std::env::consts::OS, "arch": std::env::consts::ARCH})
}

async fn api_engines(State(app): State<Arc<App>>) -> Json<Value> {
    // 并行拉版本（每个 6 s 超时），别让一个慢仓库把整页拖住
    let mut tasks = vec![];
    for e in ENGINES {
        let vers = app.vers.clone();
        tasks.push(async move {
            // 优先用 MoeStrata 安装的 engines/<id>/current/bin/<bin>，其次才是 PATH
            let managed = install::engines_root().join(e.id).join("current").join("bin").join(e.bin);
            let path = if managed.is_file() {
                Some(managed.to_string_lossy().to_string())
            } else { which(e.bin).await };
            let ver = match &path { Some(p) => version_of_path(p).await, None => None };
            let latest = tokio::time::timeout(Duration::from_secs(6), latest_release(e.repo, &vers))
                .await.ok().unwrap_or(VersionInfo { latest: None, published: None, url: None, checked_at: now() });
            (e, path, ver, latest)
        });
    }
    let mut out = vec![];
    for (e, path, ver, latest) in futures_util::future::join_all(tasks).await {
        out.push(json!({
            "id": e.id, "name": e.name, "kind": e.kind, "repo": e.repo,
            "homepage": format!("https://github.com/{}", e.repo),
            "accel": e.accel, "note": e.note, "metric": e.metric,
            "installed": path.is_some(), "path": path, "version": ver,
            "latest": latest.latest, "published": latest.published, "release_url": latest.url,
            "platforms": e.platforms, "supported": e.platforms.contains(&std::env::consts::OS),
        }));
    }
    Json(json!({"ok": true, "engines": out}))
}

fn source_build_supported(id: &str) -> bool {
    matches!(id, "llamacpp" | "ikllamacpp" | "llamampere" | "vllm" | "sglang" | "ikt" | "ninfer" | "tqllm")
}

async fn api_engine_assets(State(app): State<Arc<App>>, AxPath(id): AxPath<String>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let Some(def) = ENGINES.iter().find(|e| e.id == id) else {
        return Json(json!({"ok": false, "say": "没有这个引擎"}));
    };
    let tag = match q.get("tag") {
        Some(t) if !t.is_empty() => t.clone(),
        _ => latest_release(def.repo, &app.vers).await.latest.unwrap_or_default(),
    };
    if tag.is_empty() { return Json(json!({"ok": false, "say": "拿不到最新版本号"})); }
    let assets = assets::list(def.repo, &tag).await;
    let mut by_os: HashMap<String, Vec<&assets::Asset>> = HashMap::new();
    for a in &assets { by_os.entry(a.os.clone()).or_default().push(a); }
    let installed_file = std::fs::read_to_string(install::engines_root().join(&id).join("installed.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["file"].as_str().map(|s| s.to_string()))
        .unwrap_or_default();
    let source_url = format!("https://github.com/{}/archive/refs/tags/{}.tar.gz", def.repo, tag);
    Json(json!({"ok": true, "tag": tag, "repo": def.repo, "count": assets.len(),
                "os": by_os.keys().cloned().collect::<Vec<_>>(), "assets": assets,
                "source_only": assets.is_empty(), "source_url": source_url, "build_supported": source_build_supported(&id), "native_update": id == "strata" && strata_cli().is_some(),
                "installed_file": installed_file}))
}

fn strata_cli() -> Option<PathBuf> {
    if let Ok(p) = std::process::Command::new("sh").arg("-c").arg("command -v strata").output() {
        let s = String::from_utf8_lossy(&p.stdout).trim().to_string();
        if !s.is_empty() { return Some(PathBuf::from(s)); }
    }
    let home = std::env::var("HOME").ok()?;
    let base = PathBuf::from(home).join(".local/share/strata/components/control");
    let mut best: Option<(Vec<u64>, PathBuf)> = None;
    for e in std::fs::read_dir(base).ok()?.flatten() {
        let p = e.path().join("bin/strata");
        if !p.is_file() { continue; }
        let v: Vec<u64> = e.file_name().to_string_lossy().split('.').filter_map(|x| x.parse().ok()).collect();
        if best.as_ref().map(|(bv, _)| v > *bv).unwrap_or(true) { best = Some((v, p)); }
    }
    best.map(|(_, p)| p)
}

async fn api_engine_native_update(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    if id != "strata" { return Json(json!({"ok": false, "say": "该引擎没有官方更新器"})); }
    let Some(cli) = strata_cli() else { return Json(json!({"ok": false, "say": "没有找到 strata 命令"})); };
    let base = install::engines_root().join(&id);
    let _ = std::fs::create_dir_all(&base);
    let status_p = base.join("native-status.json");
    let log_p = base.join("native-update.log");
    let _ = std::fs::write(&status_p, json!({"phase":"running","say":"调用官方更新器…","started":unix_secs()}).to_string());
    let log2 = log_p.clone(); let status2 = status_p.clone();
    let cli_path = cli.clone(); let cli_str = cli.to_string_lossy().to_string();
    tokio::spawn(async move {
        let mut ok = false;
        for attempt in 1..=3 {
            let logf = std::fs::OpenOptions::new().create(true).append(true).open(&log2).unwrap();
            let logf2 = logf.try_clone().unwrap();
            let out = tokio::process::Command::new(&cli_path)
                .args(["update", "--yes", "--stop-model", "--start-again", "--output", "jsonl"])
                .stdout(std::process::Stdio::from(logf))
                .stderr(std::process::Stdio::from(logf2))
                .status().await;
            ok = out.map(|s| s.success()).unwrap_or(false);
            if ok { break; }
            if attempt < 3 {
                let _ = std::fs::OpenOptions::new().create(true).append(true).open(&log2)
                    .and_then(|mut f| { use std::io::Write; writeln!(f, "\n[重试] 官方更新器失败，第 {} 次重试（断点续传）…", attempt) });
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
        let _ = std::fs::write(&status2, json!({"phase": if ok {"done"} else {"failed"},
            "say": if ok {"官方引擎更新完成"} else {"官方更新器重试 3 次仍失败，看日志"},
            "finished": unix_secs()}).to_string());
    });
    Json(json!({"ok": true, "say": "已调用 Strata 官方更新器（会先停止模型，完成后拉起）", "cli": cli_str}))
}

async fn api_engine_native_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").map(|s| s.as_str()).unwrap_or("strata");
    let base = install::engines_root().join(id);
    let st = std::fs::read_to_string(base.join("native-status.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(json!({"phase":"idle"}));
    let tail = std::fs::read_to_string(base.join("native-update.log")).ok()
        .map(|t| t.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    Json(json!({"ok": true, "status": st, "log_tail": tail}))
}

async fn api_engine_build(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let Some(def) = ENGINES.iter().find(|e| e.id == id) else {
        return Json(json!({"ok": false, "say": "没有这个引擎"}));
    };
    if !source_build_supported(&id) {
        return Json(json!({"ok": false, "say": "该引擎暂未提供内置构建适配，请下载源码包手动编译"}));
    }
    let base = install::engines_root().join(&id);
    let src = base.join("src");
    let log = base.join("build.log");
    let status_p = base.join("build-status.json");
    let _ = std::fs::create_dir_all(&base);
    let repo = def.repo.clone();
    let script = format!(r#"set -e
mkdir -p '{base}/src'
cd '{base}/src'
if [ ! -d .git ]; then
  echo '== 克隆源码 =='
  git clone --depth 1 'https://github.com/{repo}.git' .
fi
if [ -f CMakeLists.txt ]; then
  echo '== CMake 配置 =='
  cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
  echo '== 编译 =='
  cmake --build build -j"$(nproc)"
elif [ -f pyproject.toml ] || [ -f requirements.txt ] || [ -f setup.py ]; then
  echo '== Python 环境 =='
  python3 -m venv .venv
  .venv/bin/pip install -U pip
  if [ -f pyproject.toml ]; then .venv/bin/pip install -e .
  elif [ -f setup.py ]; then .venv/bin/pip install -e .
  else .venv/bin/pip install -r requirements.txt; fi
elif [ -f forge.toml ]; then
  echo '== Forge 构建 =='
  HAVE_FORGE=$(command -v forge || find '{base}/toolchain' -name forge -type f 2>/dev/null | head -1)
  if [ -z "$HAVE_FORGE" ]; then
    echo '== 自动安装 March/forge（预编译包）=='
    TAG=$(curl -s https://github.com/march-language/march/releases.atom | grep -o 'Repository/[0-9]*/v[^<]*' | head -1 | sed 's#.*/##')
    case '{base}' in */strata) TAG=v0.7.0 ;; esac
    ARCH=linux-x86_64
    [ "$(uname -m)" = "aarch64" ] && ARCH=linux-aarch64
    mkdir -p '{base}/toolchain'
    curl -L --fail --retry 8 --retry-all-errors --retry-delay 2 -o /tmp/march-forge.tar.gz "https://github.com/march-language/march/releases/download/$TAG/march-$TAG-$ARCH.tar.gz"
    tar -xzf /tmp/march-forge.tar.gz -C '{base}/toolchain'
  fi
  FORGE=$(command -v forge || find '{base}/toolchain' -name forge -type f 2>/dev/null | head -1)
  if [ -z "$FORGE" ]; then echo 'forge 安装失败'; exit 2; fi
  export PATH="$(dirname "$FORGE"):$PATH"
  echo "使用 forge: $FORGE"
  forge build --release
elif [ -f Cargo.toml ]; then
  echo '== Cargo 构建 =='
  cargo build --release
else
  echo '未识别构建系统（支持 CMake / pyproject / requirements / setup.py / forge.toml / Cargo.toml）'; exit 2
fi
echo '== 安装产物 =='
mkdir -p '{base}/current/bin'
found=0
for d in build/bin build .venv/bin; do
  if [ -d "$d" ]; then
    find "$d" -maxdepth 1 -type f -perm -111 -exec cp -f {} '{base}/current/bin/' \; && found=1
  fi
done
printf '{{"file":"source-build","tag":"source","at":%s}}' "$(date +%s)" > '{base}/installed.json'
echo "== 完成（可执行文件：$found）=="
"#, base = base.display(), repo = repo);
    let _ = std::fs::write(&status_p, json!({"phase":"running","say":"构建中","started":unix_secs()}).to_string());
    let log2 = log.clone(); let status2 = status_p.clone();
    tokio::spawn(async move {
        let out = tokio::process::Command::new("sh").arg("-c").arg(script)
            .stdout(std::process::Stdio::from(std::fs::File::create(&log2).unwrap()))
            .stderr(std::process::Stdio::from(std::fs::OpenOptions::new().append(true).open(&log2).unwrap()))
            .status().await;
        let ok = out.map(|s| s.success()).unwrap_or(false);
        let _ = std::fs::write(&status2, json!({"phase": if ok {"done"} else {"failed"},
            "say": if ok {"编译完成，产物在源码目录/build 或 .venv"} else {"编译失败，看日志"},
            "finished": unix_secs()}).to_string());
    });
    Json(json!({"ok": true, "say": "已在后台开始拉源码并编译", "log": log.to_string_lossy()}))
}

async fn api_engine_build_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").map(|s| s.as_str()).unwrap_or("");
    let base = install::engines_root().join(id);
    let st = std::fs::read_to_string(base.join("build-status.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(json!({"phase":"idle"}));
    let tail = std::fs::read_to_string(base.join("build.log")).ok()
        .map(|t| t.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    Json(json!({"ok": true, "status": st, "log_tail": tail}))
}

async fn api_engine_source(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let Some(def) = ENGINES.iter().find(|e| e.id == id) else {
        return Json(json!({"ok": false, "say": "没有这个引擎"}));
    };
    let base = install::engines_root().join(&id);
    let dst = base.join("src").to_string_lossy().to_string();
    if std::path::Path::new(&format!("{dst}/.git")).exists() {
        return Json(json!({"ok": true, "say": "源码已存在，可直接 git pull", "path": dst}));
    }
    let _ = std::fs::create_dir_all(&base);
    let log = base.join("clone.log").to_string_lossy().to_string();
    let url = format!("https://github.com/{}.git", def.repo);
    let out = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("git clone --depth 1 '{url}' '{dst}' >> '{log}' 2>&1"))
        .spawn();
    match out {
        Ok(_) => Json(json!({"ok": true, "say": "已在后台克隆源码，稍后刷新看结果",
                              "path": dst, "log": log, "repo": def.repo})),
        Err(e) => Json(json!({"ok": false, "say": format!("启动 git 失败：{e}")})),
    }
}

async fn api_engine_source_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").map(|s| s.as_str()).unwrap_or("");
    let base = install::engines_root().join(id);
    let dst = base.join("src").to_string_lossy().to_string();
    let log = base.join("clone.log").to_string_lossy().to_string();
    let done = std::path::Path::new(&format!("{dst}/.git")).exists();
    let tail = std::fs::read_to_string(&log).ok()
        .map(|t| t.lines().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    Json(json!({"ok": true, "id": id, "cloned": done, "path": dst, "log_tail": tail,
                "build_hint": "多数引擎：cmake -B build && cmake --build build -j；Python 引擎：pip install -e ."}))
}

async fn engine_instance_names(app: &Arc<App>, engine: &str) -> Vec<String> {
    app.instances.lock().await.iter()
        .filter(|i| i.engine == engine && !i.url.is_empty())
        .map(|i| if i.name.is_empty() { i.id.clone() } else { i.name.clone() })
        .collect()
}

async fn stop_engine_instances(app: &Arc<App>, engine: &str) {
    let list = app.instances.lock().await.clone();
    for i in list {
        if i.engine == engine && !i.url.is_empty() {
            let _ = api_stop(State(app.clone()), AxPath(i.id.clone())).await;
        }
    }
}

async fn restart_engine_instances(app: &Arc<App>, engine: &str) {
    let list = app.instances.lock().await.clone();
    for i in list {
        if i.engine == engine && !i.url.is_empty() {
            let _ = api_stop(State(app.clone()), AxPath(i.id.clone())).await;
            tokio::time::sleep(Duration::from_millis(300)).await;
            let _ = api_start(State(app.clone()), AxPath(i.id.clone())).await;
        }
    }
}

async fn api_download(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let engine = body["engine"].as_str().unwrap_or("").to_string();
    let name = body["name"].as_str().unwrap_or("").to_string();
    let url = body["url"].as_str().unwrap_or("").to_string();
    let update = body["update"].as_bool().unwrap_or(false);
    if engine.is_empty() || url.is_empty() { return Json(json!({"ok": false, "say": "缺 engine/url"})); }
    // 引擎包直接落到 engines/<id>/，安装/更新时原地解包替换
    let dir = install::engines_root().join(&engine);
    let dst = dir.join(&name);
    // 已经下过同一个包：不再重复下载；选“更新”就直接解包安装
    let mut cached = dst.is_file() && std::fs::metadata(&dst).map(|m| m.len() > 0).unwrap_or(false);
    if cached {
        if let Ok(cli) = reqwest::Client::builder().timeout(Duration::from_secs(8)).build() {
            if let Ok(r) = cli.head(&url).header("User-Agent", "MoeStrata").send().await {
                if let Some(len) = r.headers().get("content-length").and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok()) {
                    if let Ok(md) = std::fs::metadata(&dst) { cached = md.len() == len; }
                }
            }
        }
    }
    if cached {
        if update {
            install::queued(&engine);
            let (e2, n2) = (engine.clone(), name.clone());
            let app3 = app.clone();
            let eng_stop = engine.clone();
            tokio::spawn(async move {
                let names = engine_instance_names(&app3, &eng_stop).await;
                install::set_phase(&eng_stop, "stopping", 5,
                    &format!("需要停止 {} 个正在使用该引擎的实例：{}；正在停止…", names.len(), names.join("、")));
                stop_engine_instances(&app3, &eng_stop).await;
                let ok = tokio::task::spawn_blocking(move || install::install(&e2, &n2))
                    .await.map(|r| r["ok"].as_bool().unwrap_or(false)).unwrap_or(false);
                if ok { restart_engine_instances(&app3, &engine).await; }
            });
            return Json(json!({"ok": true, "cached": true, "installing": true,
                "say": "安装包已存在，开始安装/更新"}));
        }
        return Json(json!({"ok": true, "cached": true,
            "say": "安装包已存在，无需重复下载；需要安装请点「更新」"}));
    }
    if update { install::queued(&engine); }
    let id = assets::start_at(app.jobs.clone(), engine.clone(), name.clone(), url, dir, None).await;
    if update {
        let app2 = app.clone();
        let engine2 = engine.clone();
        let name2 = name.clone();
        let job2 = id.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let st = { let m = app2.jobs.lock().await; m.get(&job2).map(|j| j.state.clone()) };
                match st.as_deref() {
                    Some("done") => {
                        let names = engine_instance_names(&app2, &engine2).await;
                        install::set_phase(&engine2, "stopping", 5,
                            &format!("需要停止 {} 个正在使用该引擎的实例：{}；正在停止…", names.len(), names.join("、")));
                        stop_engine_instances(&app2, &engine2).await;
                        let (e3, n3) = (engine2.clone(), name2.clone());
                        let ok = tokio::task::spawn_blocking(move || install::install(&e3, &n3))
                            .await.map(|r| r["ok"].as_bool().unwrap_or(false)).unwrap_or(false);
                        if ok { restart_engine_instances(&app2, &engine2).await; }
                        let mut m = app2.jobs.lock().await;
                        if let Some(j) = m.get_mut(&job2) {
                            j.say = if ok { "下载并更新完成，使用该引擎的实例已重启".to_string() }
                                    else { "下载完成，更新失败，看安装状态".to_string() };
                        }
                        break;
                    }
                    Some("failed") | Some("cancelled") | None => break,
                    _ => {}
                }
            }
        });
    }
    Json(json!({"ok": true, "id": id, "update": update}))
}


// ---------------------------------------------------------------- 格式转换

// ---------------------------------------------------------------- 存储

/// 下载完成后自动登记实例（.gguf/.basalt/.ninfer），按类型选引擎
fn auto_instance_for(name: &str, path: &str) -> Option<Value> {
    let lower = name.to_lowercase();
    let engine = if lower.ends_with(".basalt") { "basalt" }
        else if lower.ends_with(".ninfer") { "ninfer" }
        else if lower.ends_with(".gguf") { "llamacpp" }
        else { return None; };
    if lower.contains("mmproj") || lower.contains("draft") || lower.contains("-mtp") { return None; }
    let fname = std::path::Path::new(name).file_name()?.to_string_lossy().to_string();
    let stem = std::path::Path::new(&fname).file_stem()?.to_string_lossy().to_string();
    if stem.is_empty() { return None; }
    let id: String = stem.to_lowercase().chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let id = id.trim_matches('-').to_string();
    if id.is_empty() { return None; }
    Some(json!({
        "id": id, "name": stem, "engine": engine,
        "model_file": path, "port": 0, "gpu": "gpu0",
        "kv": "int8",
        "ctx": 32768, "ncmoe": -1, "threads": 12,
        "note": "下载后自动登记，参数待确认"
    }))
}

async fn auto_register_loop(app: Arc<App>) {
    loop {
        tokio::time::sleep(Duration::from_secs(4)).await;
        let done: Vec<(String, String)> = {
            let m = app.jobs.lock().await;
            m.values().filter(|j| j.state == "done" && !j.path.is_empty())
                .map(|j| (j.name.clone(), j.path.clone())).collect()
        };
        for (name, path) in done {
            let mut insts = app.instances.lock().await;
            if insts.iter().any(|m| serde_json::to_value(m).ok().and_then(|v| v["model_file"].as_str().map(|s| s.to_string())) == Some(path.clone())) { continue; }
            let Some(mut m) = auto_instance_for(&name, &path) else { continue };
            let mut id = m["id"].as_str().unwrap_or("model").to_string();
            let mut n = 2;
            while insts.iter().any(|x| serde_json::to_value(x).ok().and_then(|v| v["id"].as_str().map(|s| s.to_string())) == Some(id.clone())) {
                id = format!("{}-{}", m["id"].as_str().unwrap_or("model"), n); n += 1;
            }
            let next_port = insts.iter().filter_map(|x| serde_json::to_value(x).ok().and_then(|v| v["port"].as_u64())).max().unwrap_or(8080) + 1;
            m["id"] = json!(id); m["port"] = json!(next_port);
            match serde_json::from_value::<Instance>(m) {
                Ok(inst) => {
                    let mut list: Vec<Instance> = insts.clone();
                    list.push(inst.clone());
                    if let Err(e) = save_instances(&list) { eprintln!("auto-register save: {e}"); }
                    insts.push(inst);
                }
                Err(e) => eprintln!("auto-register parse: {e}"),
            }
            eprintln!("[auto] registered instance {} -> {}", id, path);
        }
    }
}

async fn api_storage(State(app): State<Arc<App>>) -> Json<Value> {
    let mut v = storage::candidates();
    let insts = app.instances.lock().await;
    let mut rows = vec![];
    for m in insts.iter() {
        let mv = serde_json::to_value(m).unwrap_or(Value::Null);
        if let Some(f) = mv["model_file"].as_str() {
            let p = std::path::Path::new(f);
            let bytes = std::fs::metadata(p).map(|x| x.len()).unwrap_or(0);
            let mount = storage::mount_of(f);
            rows.push(json!({"id": mv["id"], "name": mv["name"], "path": f, "bytes": bytes, "mount": mount, "exists": p.exists()}));
        }
    }
    v["instances"] = json!(rows);
    v["downloads_dir"] = json!(storage::models_dir().join("downloads").display().to_string());
    Json(v)
}

async fn api_storage_set(Json(body): Json<Value>) -> Json<Value> {
    let dir = body["models_dir"].as_str().unwrap_or("").to_string();
    if let Err(e) = storage::ensure_dir(&dir) { return Json(json!({"ok": false, "say": e})); }
    let c = storage::Cfg { models_dir: dir.clone() };
    match storage::save(&c) {
        Ok(_) => Json(json!({"ok": true, "models_dir": dir, "say": "已切换存储目录"})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

async fn api_storage_move(Json(body): Json<Value>) -> Json<Value> {
    let src = body["path"].as_str().unwrap_or("").to_string();
    let dst = body["to"].as_str().unwrap_or("").to_string();
    if dst.is_empty() { return Json(json!({"ok": false, "say": "缺目标目录"})); }
    match storage::move_path(&src, &dst) {
        Ok(p) => Json(json!({"ok": true, "target": p, "say": "已开始迁移（后台）"})),
        Err(e) => Json(json!({"ok": false, "say": e})),
    }
}

/// 优先用 Python 的 convert_build.py（工具登记/argv/输出建议）；脚本不可用时回退内置 Rust，保证兼容。
fn py_convert(args: &[&str]) -> Option<Value> {
    let mut cands = vec![std::path::PathBuf::from("/data/apps/moestrata/scripts/convert_build.py")];
    cands.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/convert_build.py"));
    for script in cands {
        if !script.is_file() { continue; }
        let out = std::process::Command::new("python3").arg(script).args(args).output().ok()?;
        if out.status.success() {
            if let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) { return Some(v); }
        }
    }
    None
}

async fn api_convert_tools() -> Json<Value> {
    match py_convert(&["--tools"]) { Some(v) => Json(v), None => Json(convert::tools()) }
}

async fn api_convert(Json(mut body): Json<Value>) -> Json<Value> {
    let tool = body["tool"].as_str().unwrap_or("").to_string();
    if body["out_file"].as_str().map(|x| x.trim().is_empty()).unwrap_or(true) {
        if let Some(p) = convert::suggest_out(&tool, &body) { body["out_file"] = json!(p); }
    }
    let built = py_convert(&["--build", "--tool", &tool, "--params", &body.to_string()]);
    let (bin, args, cwd) = match built {
        Some(v) => (v["bin"].as_str().unwrap_or("").to_string(),
                    v["args"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default(),
                    v["cwd"].as_str().unwrap_or("").to_string()),
        None => match convert::build(&tool, &body) {
            Ok(v) => v,
            Err(e) => return Json(json!({"ok": false, "say": e})),
        },
    };
    if bin.is_empty() { return Json(json!({"ok": false, "say": "构建命令为空"})); }
    let dir = moe_home().join("convert"); let dir = dir.to_string_lossy().to_string();
    let _ = std::fs::create_dir_all(&dir);
    let id = format!("{}-{}", tool, (now_ts() as u64));
    let log = format!("{dir}/{id}.log");
    let env = if bin.contains("llama-prism") {
        "LD_LIBRARY_PATH=/data/opt/cuda-13.1/usr/local/cuda-13.1/lib64:/data/opt/llama-prism "
    } else if bin.contains("llama-cpp-giga") {
        "LD_LIBRARY_PATH=/data/opt/cuda-13.1/usr/local/cuda-13.1/lib64 "
    } else { "" };
    let script = format!("cd '{}' && {}exec {} {} >> '{}' 2>&1",
        cwd, env, bin, args.iter().map(|a| shell_quote(a)).collect::<Vec<_>>().join(" "), log);
    match std::process::Command::new("sh").arg("-c").arg(&script).spawn() {
        Ok(ch) => Json(json!({"ok": true, "id": id, "pid": ch.id(), "log": log,
            "out_file": body["out_file"], "say": format!("已开始转换，日志在 {log}")})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

fn shell_quote(s: &str) -> String { format!("'{}'", s.replace('\'', "'\\''")) }

fn now_ts() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) }

async fn api_nvfp4_auto(Json(body): Json<Value>) -> Json<Value> {
    let base = body["base"].as_str().unwrap_or("").trim().to_string();
    if !std::path::Path::new(&base).is_file() {
        return Json(json!({"ok": false, "say": "基础 .basalt 包不存在"}));
    }
    let id = format!("nvfp4-auto-{}", now_ts() as u64);
    let dir = moe_home().join("convert"); let _ = std::fs::create_dir_all(&dir);
    let log = dir.join(format!("{id}.log")).to_string_lossy().to_string();
    let script = "/data/apps/moestrata/scripts/nvfp4_auto.py";
    if !std::path::Path::new(script).is_file() {
        return Json(json!({"ok": false, "say": "缺少 scripts/nvfp4_auto.py，请先部署脚本"}));
    }
    let logf = std::fs::File::create(&log).ok();
    let mut cmd = tokio::process::Command::new("python3");
    cmd.args([script, "--base", &base, "--yes"])
        .stdout(std::process::Stdio::from(logf.unwrap()))
        .stderr(std::process::Stdio::from(std::fs::OpenOptions::new().append(true).open(&log).unwrap()));
    match cmd.spawn() {
        Ok(ch) => Json(json!({"ok": true, "id": id, "pid": ch.id(), "log": log, "say": "一键 NVFP4 已启动"})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

async fn api_nvfp4_auto_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").cloned().unwrap_or_default();
    let log = moe_home().join("convert").join(format!("{id}.log"));
    let txt = std::fs::read_to_string(&log).unwrap_or_default();
    let tail: String = txt.lines().rev().take(20).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
    let done = txt.contains("[done]") || (txt.contains("转换耗时") && !txt.contains("[failed]"));
    let failed = txt.contains("[failed]") || txt.contains("Traceback") || txt.contains("没有找到") || txt.contains("缺少 llmcompressor");
    Json(json!({"ok": true, "done": done, "failed": failed, "tail": tail}))
}

async fn api_convert_find_checkpoint(Json(body): Json<Value>) -> Json<Value> {
    let base = body["base"].as_str().unwrap_or("");
    let stem = std::path::Path::new(base).file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
    let name = stem.replace("-nvfp4", "").replace("_nvfp4", "");
    if name.is_empty() { return Json(json!({"ok": false, "say": "先填基础 .basalt 包"})); }
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().unwrap();
    let mut out: Vec<Value> = vec![];
    for q in [format!("{name} nvfp4"), format!("{name} modelopt"), name.clone()] {
        let url = format!("https://huggingface.co/api/models?search={}&limit=12&sort=downloads&direction=-1", urlencode_q(&q));
        if let Ok(r) = cli.get(&url).header("User-Agent", "MoeStrata").send().await {
            if let Ok(v) = r.json::<Value>().await {
                if let Some(arr) = v.as_array() {
                    for m in arr {
                        let id = m["id"].as_str().unwrap_or("").to_string();
                        if id.is_empty() { continue; }
                        let low = id.to_lowercase();
                        if low.contains("basalt") || !(low.contains("nvfp4") || low.contains("modelopt")) { continue; }
                        if out.iter().any(|x| x["id"] == id) { continue; }
                        out.push(json!({"id": id, "downloads": m["downloads"].as_u64().unwrap_or(0),
                            "likes": m["likes"].as_u64().unwrap_or(0),
                            "url": format!("https://huggingface.co/{id}")}));
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| b["downloads"].as_u64().unwrap_or(0).cmp(&a["downloads"].as_u64().unwrap_or(0)));
    out.truncate(12);
    Json(json!({"ok": true, "model": name, "items": out}))
}

fn urlencode_q(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-'|'_'|'.'|'~') { c.to_string() } else { format!("%{:02X}", c as u32) }).collect()
}

async fn api_convert_checkpoint_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let repo = q.get("repo").cloned().unwrap_or_default();
    if !repo.contains('/') { return Json(json!({"ok": false, "say": "缺 repo"})); }
    let key = repo.replace('/', "_");
    let st = std::fs::read_to_string(format!("/data/apps/moestrata/convert/ckpt-{key}.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(json!({"phase":"idle"}));
    let tail = std::fs::read_to_string(format!("/data/apps/moestrata/convert/ckpt-{key}.log")).ok()
        .map(|t| t.lines().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    Json(json!({"ok": true, "status": st, "log_tail": tail}))
}

async fn api_convert_download_checkpoint(Json(body): Json<Value>) -> Json<Value> {
    let repo = body["repo"].as_str().unwrap_or("").to_string();
    if !repo.contains('/') || repo.chars().any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '/'|'-'|'_'|'.'))) {
        return Json(json!({"ok": false, "say": "仓库名不合法"}));
    }
    let dir = format!("/data/models/checkpoints/{}", repo.replace('/', "_"));
    let _ = std::fs::create_dir_all("/data/models/checkpoints");
    let log = format!("/data/apps/moestrata/convert/ckpt-{}.log", repo.replace('/', "_"));
    let status = format!("/data/apps/moestrata/convert/ckpt-{}.json", repo.replace('/', "_"));
    let _ = std::fs::write(&status, json!({"phase":"running","repo":repo,"dir":dir,"started":unix_secs()}).to_string());
    let repo2 = repo.clone(); let dir2 = dir.clone(); let log2 = log.clone(); let st2 = status.clone();
    tokio::spawn(async move {
        let out = tokio::process::Command::new(std::env::var("HOME").map(|h| format!("{h}/.local/bin/hf")).unwrap_or_else(|_| "hf".into()))
            .args(["download", &repo2, "--local-dir", &dir2])
            .stdout(std::process::Stdio::from(std::fs::File::create(&log2).unwrap()))
            .stderr(std::process::Stdio::from(std::fs::OpenOptions::new().append(true).open(&log2).unwrap()))
            .status().await;
        let ok = out.map(|s| s.success()).unwrap_or(false);
        let _ = std::fs::write(&st2, json!({"phase": if ok {"done"} else {"failed"},
            "say": if ok {"checkpoint 下载完成"} else {"下载失败，看日志"}, "dir": dir2,
            "finished": unix_secs()}).to_string());
    });
    Json(json!({"ok": true, "dir": dir, "log": log, "status": status, "say": "已在后台下载 checkpoint"}))
}

async fn api_convert_suggest(Json(body): Json<Value>) -> Json<Value> {
    let tool = body["tool"].as_str().unwrap_or("");
    if let Some(v) = py_convert(&["--suggest", "--tool", tool, "--params", &body.to_string()]) {
        if v["ok"].as_bool().unwrap_or(false) {
            return Json(json!({"ok": true, "out_file": v["out_file"]}));
        }
    }
    match convert::suggest_out(tool, &body) {
        Some(p) => Json(json!({"ok": true, "out_file": p})),
        None => Json(json!({"ok": false, "say": "还缺少源文件/基础包，先填前面的输入"})),
    }
}

async fn api_convert_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").cloned().unwrap_or_default();
    let log = moe_home().join("convert").join(format!("{id}.log")).to_string_lossy().to_string();
    let txt = std::fs::read_to_string(&log).unwrap_or_default();
    let tail: Vec<&str> = txt.lines().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect();
    Json(json!({"ok": true, "id": id, "bytes": txt.len(), "tail": tail.join("\n")}))
}

async fn api_dl_settings() -> Json<Value> {
    let c = assets::load_cfg();
    Json(json!({"ok": true, "cfg": c}))
}

async fn api_dl_settings_set(Json(body): Json<Value>) -> Json<Value> {
    let mut c = assets::load_cfg();
    if let Some(v) = body["threads"].as_u64() { c.threads = (v as usize).clamp(1, 16); }
    if let Some(v) = body["chunk_mb"].as_u64() { c.chunk_mb = (v as usize).clamp(1, 64); }
    if let Some(v) = body["auto"].as_bool() { c.auto = v; }
    if let Some(v) = body["mirror"].as_str() { c.mirror = v.to_string(); }
    if let Some(v) = body["proxy"].as_str() { c.proxy = v.to_string(); }
    if let Some(arr) = body["mirrors"].as_array() {
        c.mirrors = arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
    }
    match assets::save_cfg(&c) {
        Ok(_) => Json(json!({"ok": true, "cfg": c, "say": "已保存"})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

async fn api_dl_probe_stream(Json(body): Json<Value>) -> Response {
    let url = body["url"].as_str().unwrap_or("").to_string();
    if url.is_empty() { return (StatusCode::BAD_REQUEST, "缺 url").into_response(); }
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Value>(32);
    tokio::spawn(async move { assets::probe_stream(&url, tx).await; });
    let (out_tx, out_rx) = tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(32);
    tokio::spawn(async move {
        while let Some(v) = rx.recv().await {
            let line = format!("{}\n", v);
            if out_tx.send(Ok(bytes::Bytes::from(line))).await.is_err() { break; }
        }
    });
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/x-ndjson; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(ReceiverStream::new(out_rx)))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn api_dl_probe(Json(body): Json<Value>) -> Json<Value> {
    let url = body["url"].as_str().unwrap_or("");
    if url.is_empty() {
        return Json(json!({"ok": false, "say": "缺 url"}));
    }
    let list = assets::probe(url).await;
    Json(json!({"ok": true, "results": list}))
}

async fn api_download_delete(State(app): State<Arc<App>>, AxPath(id): AxPath<String>,
                             Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let purge = q.get("purge").map(|v| v == "1" || v == "true").unwrap_or(false);
    let mut m = app.jobs.lock().await;
    let out = assets::remove(&mut m, &id, purge);
    assets::save_jobs(&m);
    Json(out)
}

async fn api_open_path(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let p = q.get("path").cloned().unwrap_or_default();
    if p.is_empty() || !p.starts_with("/data/") { return Json(json!({"ok": false, "say": "只允许打开 /data 下的目录"})); }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(&p).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(&p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(&p).spawn();
    Json(json!({"ok": true}))
}

async fn api_download_pause(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let mut m = app.jobs.lock().await;
    if let Some(j) = m.get_mut(&id) {
        if j.state == "running" { j.state = "paused".into(); j.say = "已暂停（可继续）".into(); j.speed_bps = 0.0; return Json(json!({"ok": true})); }
    }
    Json(json!({"ok": false, "say": "任务不在运行"}))
}

fn hf_parts(u: &str) -> Option<(String, String)> {
    for host in ["https://huggingface.co/", "https://hf-mirror.com/"] {
        if let Some(rest) = u.strip_prefix(host) {
            if let Some((repo, tail)) = rest.split_once("/resolve/") {
                if let Some((_rev, file)) = tail.split_once('/') {
                    return Some((repo.to_string(), file.to_string()));
                }
            }
        }
    }
    None
}

async fn modelscope_url(repo: &str, file: &str) -> Option<(String, u64)> {
    for rev in ["main", "master"] {
        let cand = format!("https://modelscope.cn/models/{repo}/resolve/{rev}/{file}");
        // 与下载器同款客户端：魔搭域名绕过 Clash TUN 假 IP，强制直连
        let cli = assets::client_for(&cand, 15);
        if let Ok(r) = cli.get(&cand).header("Range", "bytes=0-0").send().await {
            if r.status() == reqwest::StatusCode::PARTIAL_CONTENT {
                let total = r.headers().get("content-range").and_then(|v| v.to_str().ok())
                    .and_then(|v| v.rsplit('/').next().and_then(|x| x.parse::<u64>().ok())).unwrap_or(0);
                if total > 0 { return Some((cand, total)); }
            }
        }
    }
    None
}

async fn api_download_switch(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let job = { let m = app.jobs.lock().await; m.get(&id).cloned() };
    let Some(j) = job else { return Json(json!({"ok": false, "say": "没有这个任务"})); };
    if j.engine != "models" { return Json(json!({"ok": false, "say": "只有模型下载支持换源"})); }
    let Some((repo, file)) = hf_parts(&j.url) else { return Json(json!({"ok": false, "say": "解析不了当前下载地址"})); };
    let Some((newurl, total)) = modelscope_url(&repo, &file).await else {
        return Json(json!({"ok": false, "say": "魔搭没有同名文件，保持原源"}));
    };
    if j.total > 0 && total != j.total {
        return Json(json!({"ok": false, "say": format!("魔搭文件大小不一致（{} vs {}），保持原源", total, j.total)}));
    }
    if j.url == newurl { return Json(json!({"ok": true, "say": "已经是魔搭源"})); }
    {
        let mut m = app.jobs.lock().await;
        if let Some(x) = m.get_mut(&id) { x.state = "cancelled".into(); x.say = "切换下载源…".into(); }
    }
    tokio::time::sleep(Duration::from_millis(600)).await;
    let rel = if j.rel.is_empty() { j.name.clone() } else { j.rel.clone() };
    let dest = if !j.dest.is_empty() { PathBuf::from(&j.dest) } else { assets::engine_dir().join(&j.engine) };
    assets::start_at(app.jobs.clone(), "models".into(), rel, newurl, dest, Some(j.name.clone())).await;
    Json(json!({"ok": true, "say": "已切到魔搭源，继续断点续传"}))
}

async fn api_download_resume(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let job = { let m = app.jobs.lock().await; m.get(&id).cloned() };
    let Some(j) = job else { return Json(json!({"ok": false, "say": "没有这个任务"})); };
    if j.state != "paused" && j.state != "failed" { return Json(json!({"ok": false, "say": "任务不在暂停/失败状态"})); }
    if !j.live || j.state == "failed" {
        // 服务重启后记录还在、工作线程没了：按原 URL/目标目录重新拉起（.part 会续传）
        let mut url = j.url.clone();
        // 续传时重新探测：优先魔搭同名仓库（国内更快），保留 .part 分块
        if j.engine == "models" && !url.contains("modelscope.cn") {
            if let Some((repo, file)) = hf_parts(&url) {
                if let Some((c, t)) = modelscope_url(&repo, &file).await {
                    if j.total == 0 || t == j.total { url = c; }
                }
            }
        }
        let rel = if j.rel.is_empty() { j.name.clone() } else { j.rel.clone() };
        let dest = if !j.dest.is_empty() {
            PathBuf::from(&j.dest)
        } else {
            std::path::Path::new(&j.path).parent().map(|p| p.to_path_buf())
                .unwrap_or_else(|| assets::engine_dir().join(&j.engine))
        };
        assets::start_at(app.jobs.clone(), j.engine.clone(), rel, url, dest, Some(j.name.clone())).await;
        return Json(json!({"ok": true, "say": "已从失败点继续（断点续传）"}));
    }
    let mut m = app.jobs.lock().await;
    if let Some(j) = m.get_mut(&id) { j.state = "running".into(); j.say = "继续下载".into(); }
    Json(json!({"ok": true}))
}

async fn api_download_cancel(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let mut m = app.jobs.lock().await;
    if let Some(j) = m.get_mut(&id) {
        j.state = "cancelled".into();
        j.say = "已取消".into();
        Json(json!({"ok": true, "say": "已取消"}))
    } else { Json(json!({"ok": false, "say": "没有这个任务"})) }
}

async fn api_downloads(State(app): State<Arc<App>>) -> Json<Value> {
    let map = app.jobs.lock().await;
    Json(assets::view(&map))
}


// ---------------------------------------------------------------- advisor / cloud
#[derive(Clone, Serialize, Deserialize)]
struct CloudCfg {
    id: String,
    name: String,
    base_url: String,
    api_key: String,
    model: String,
    #[serde(default)] enabled: bool,
    #[serde(default = "d_timeout")] timeout_s: u64,
    #[serde(default = "d_maxtok")] max_tokens: u32,
    #[serde(default)] temperature: f32,
    #[serde(default)] headers: String,
    #[serde(default)] proxy: String,
    #[serde(default)] vendor: String,
    /// 每个模型的能力配置：{model_id: {modalities, ctx, max_tokens, reasoning, efforts:[...]}}
    #[serde(default)] models: std::collections::BTreeMap<String, Value>,
}

fn d_timeout() -> u64 { 120 }
fn d_maxtok() -> u32 { 4096 }

fn cloud_path() -> PathBuf { paths::home().join("config/cloud.json") }

fn load_cloud() -> Vec<CloudCfg> {
    let mut list: Vec<CloudCfg> = std::fs::read_to_string(cloud_path()).ok()
        .and_then(|s| serde_json::from_str::<Vec<CloudCfg>>(&s).ok())
        .unwrap_or_default();
    for c in list.iter_mut() {
        if c.timeout_s == 0 { c.timeout_s = 120; }
        if c.max_tokens == 0 { c.max_tokens = 4096; }
    }
    list
}


fn vendors() -> Vec<Value> {
    vec![
        json!({"id":"deepseek","name":"DeepSeek 深度求索","base_url":"https://api.deepseek.com/v1","model":"deepseek-chat","note":"官方 OpenAI 兼容；reasoner 支持思考"}),
        json!({"id":"dashscope","name":"阿里云百炼 / 通义千问","base_url":"https://dashscope.aliyuncs.com/compatible-mode/v1","model":"qwen-plus","note":"兼容模式；qwen-max / qwen-vl 系列"}),
        json!({"id":"moonshot","name":"Moonshot Kimi","base_url":"https://api.moonshot.cn/v1","model":"moonshot-v1-8k","note":"长上下文；kimi-k2 系列"}),
        json!({"id":"zhipu","name":"智谱 GLM","base_url":"https://open.bigmodel.cn/api/paas/v4","model":"glm-4-plus","note":"GLM-4 / GLM-Z1"}),
        json!({"id":"volcengine","name":"火山方舟（豆包）","base_url":"https://ark.cn-beijing.volces.com/api/v3","model":"doubao-1.5-pro-32k","note":"需填推理接入点 ID 作为模型名"}),
        json!({"id":"hunyuan","name":"腾讯混元","base_url":"https://api.hunyuan.cloud.tencent.com/v1","model":"hunyuan-turbos-latest","note":"OpenAI 兼容"}),
        json!({"id":"baidu","name":"百度千帆","base_url":"https://qianfan.baidubce.com/v2","model":"ernie-4.5-8k-preview","note":"v2 兼容接口"}),
        json!({"id":"siliconflow","name":"硅基流动 SiliconFlow","base_url":"https://api.siliconflow.cn/v1","model":"Qwen/Qwen2.5-72B-Instruct","note":"聚合多家开源模型，含免费额度"}),
        json!({"id":"openrouter","name":"OpenRouter","base_url":"https://openrouter.ai/api/v1","model":"openai/gpt-4o-mini","note":"聚合 200+ 模型；可加 HTTP-Referer 头"}),
        json!({"id":"openai","name":"OpenAI","base_url":"https://api.openai.com/v1","model":"gpt-4o-mini","note":"官方"}),
        json!({"id":"anthropic","name":"Anthropic Claude","base_url":"https://api.anthropic.com/v1","model":"claude-sonnet-4","note":"官方原生不是 OpenAI 格式；需代理或网关转换"}),
        json!({"id":"groq","name":"Groq","base_url":"https://api.groq.com/openai/v1","model":"llama-3.3-70b-versatile","note":"低延迟推理"}),
        json!({"id":"together","name":"Together AI","base_url":"https://api.together.xyz/v1","model":"meta-llama/Llama-3.3-70B-Instruct-Turbo","note":"开源模型托管"}),
        json!({"id":"ollama","name":"本机 Ollama","base_url":"http://127.0.0.1:11434/v1","model":"qwen2.5:7b","note":"本机，无需 Key"}),
        json!({"id":"lmstudio","name":"本机 LM Studio","base_url":"http://127.0.0.1:1234/v1","model":"local-model","note":"本机，无需 Key"}),
        json!({"id":"custom","name":"自定义","base_url":"","model":"","note":"自己填 Base URL"}),
    ]
}

fn vendor_default(vid: &str) -> Option<Value> { vendors().into_iter().find(|v| v["id"].as_str()==Some(vid)) }

async fn api_cloud_vendors() -> Json<Value> { Json(json!({"ok": true, "vendors": vendors()})) }

async fn api_cloud_list() -> Json<Value> {
    let mut list = load_cloud();
    for c in list.iter_mut() { if !c.api_key.is_empty() { c.api_key = "***".into(); } }
    Json(json!({"ok": true, "providers": list}))
}

async fn api_cloud_save(Json(mut body): Json<CloudCfg>) -> Json<Value> {
    if let Some(v) = vendor_default(&body.vendor) {
        if body.base_url.trim().is_empty() {
            body.base_url = v["base_url"].as_str().unwrap_or("").to_string();
        }
        if body.id.trim().is_empty() {
            body.id = v["id"].as_str().unwrap_or("").to_string();
        }
        if body.name.trim().is_empty() {
            body.name = v["name"].as_str().unwrap_or("").to_string();
        }
    }
    if body.id.is_empty() || body.base_url.is_empty() || body.model.is_empty() {
        return Json(json!({"ok": false, "say": "厂商 / ID / 模型 至少要填"}));
    }
    let mut list = load_cloud();
    if body.api_key == "***" {
        if let Some(old) = list.iter().find(|c| c.id == body.id) { body.api_key = old.api_key.clone(); }
    }
    if let Some(pos) = list.iter().position(|c| c.id == body.id) { list[pos] = body.clone(); }
    else { list.push(body.clone()); }
    let _ = std::fs::create_dir_all(cloud_path().parent().unwrap());
    let res = std::fs::write(cloud_path(), serde_json::to_string_pretty(&list).unwrap_or_default());
    Json(json!({"ok": res.is_ok()}))
}

async fn api_cloud_delete(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("");
    let mut list = load_cloud();
    list.retain(|c| c.id != id);
    let _ = std::fs::write(cloud_path(), serde_json::to_string_pretty(&list).unwrap_or_default());
    Json(json!({"ok": true}))
}


fn cloud_client(c: &CloudCfg) -> reqwest::Client {
    let mut b = reqwest::Client::builder().timeout(Duration::from_secs(c.timeout_s.max(5)));
    if !c.proxy.trim().is_empty() {
        if let Ok(p) = reqwest::Proxy::all(c.proxy.trim()) { b = b.proxy(p); }
    }
    b.build().unwrap_or_else(|_| reqwest::Client::new())
}

fn cloud_auth(c: &CloudCfg) -> (String, Vec<(String, String)>) {
    let base = c.base_url.trim_end_matches('/').to_string();
    let mut h = vec![];
    if !c.api_key.is_empty() {
        h.push(("Authorization".to_string(), format!("Bearer {}", c.api_key)));
    }
    for line in c.headers.lines() {
        if let Some((k, v)) = line.split_once(':') {
            h.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    (base, h)
}

/// 拉取远端 /models
async fn api_cloud_models(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("");
    let list = load_cloud();
    let mut c = if let Some(x) = list.iter().find(|x| x.id == id) { x.clone() } else {
        CloudCfg { id: id.into(), name: id.into(),
            base_url: body["base_url"].as_str().unwrap_or("").into(),
            api_key: body["api_key"].as_str().unwrap_or("").into(),
            model: String::new(), enabled: true, timeout_s: 20, max_tokens: 4096,
            temperature: 0.0, headers: String::new(), proxy: String::new(),
            vendor: String::new(), models: Default::default() }
    };
    if c.api_key == "***" { if let Some(old) = list.iter().find(|x| x.id == c.id) { c.api_key = old.api_key.clone(); } }
    let (base, headers) = cloud_auth(&c);
    if base.is_empty() { return Json(json!({"ok": false, "say": "没有 Base URL"})); }
    let mut rb = cloud_client(&c).get(format!("{base}/models"));
    for (k, v) in headers { rb = rb.header(k, v); }
    match rb.send().await {
        Ok(r) => {
            let st = r.status();
            let text = r.text().await.unwrap_or_default();
            if !st.is_success() { return Json(json!({"ok": false, "say": format!("HTTP {st}: {}", text.chars().take(200).collect::<String>())})); }
            let v: Value = serde_json::from_str(&text).unwrap_or(json!({}));
            let ids: Vec<String> = v["data"].as_array().map(|a| a.iter()
                .filter_map(|m| m["id"].as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
            Json(json!({"ok": true, "models": ids, "count": ids.len()}))
        }
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

/// 测试连接：发一条 8 token 的小请求
async fn api_cloud_test(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("");
    let list = load_cloud();
    let Some(mut c) = list.iter().find(|x| x.id == id).cloned() else {
        return Json(json!({"ok": false, "say": "没有这个 provider"}));
    };
    if let Some(m) = body["model"].as_str() { if !m.is_empty() { c.model = m.to_string(); } }
    let (base, headers) = cloud_auth(&c);
    let t0 = std::time::Instant::now();
    let payload = json!({"model": c.model, "messages":[{"role":"user","content":"ping"}], "max_tokens": 8, "stream": false});
    let mut rb = cloud_client(&c).post(format!("{base}/chat/completions")).json(&payload);
    for (k, v) in headers { rb = rb.header(k, v); }
    match rb.send().await {
        Ok(r) => {
            let st = r.status(); let text = r.text().await.unwrap_or_default();
            let ms = t0.elapsed().as_millis();
            if !st.is_success() { return Json(json!({"ok": false, "ms": ms, "say": format!("HTTP {st}: {}", text.chars().take(300).collect::<String>())})); }
            let v: Value = serde_json::from_str(&text).unwrap_or(json!({}));
            let reply = v["choices"][0]["message"]["content"].as_str().unwrap_or("").chars().take(60).collect::<String>();
            Json(json!({"ok": true, "ms": ms, "model": v["model"].clone(), "reply": reply}))
        }
        Err(e) => Json(json!({"ok": false, "ms": t0.elapsed().as_millis(), "say": e.to_string()})),
    }
}


/// 按模型名猜能力：上下文 / 最大输出 / 输入类型 / 思考档
fn guess_profile(model: &str) -> Value {
    let m = model.to_lowercase();
    let has = |k: &str| m.contains(k);
    let (ctx, max_tokens, modalities, reasoning, efforts): (u64, u64, &str, bool, Vec<&str>) = if has("deepseek-reasoner") || has("deepseek-r1") {
        (65536, 8192, "text", true, vec!["low","medium","high"])
    } else if has("deepseek") {
        (65536, 8192, "text", false, vec![])
    } else if has("claude") {
        (200000, 8192, "text_image", false, vec![])
    } else if has("gemini") {
        (1048576, 8192, "text_image", false, vec![])
    } else if has("gpt-4o") || has("gpt-4.1") || has("gpt-5") {
        (128000, 16384, "text_image", has("o1")||has("o3")||has("o4")||has("gpt-5"), vec!["low","medium","high"])
    } else if has("o1") || has("o3") || has("o4") {
        (200000, 16384, "text", true, vec!["low","medium","high"])
    } else if has("qwen") && (has("vl") || has("omni") || has("vision")) {
        (131072, 8192, "text_image", false, vec![])
    } else if has("qwen") {
        (131072, 8192, "text", has("qwq")||has("thinking"), vec!["low","medium","high"])
    } else if has("glm") {
        (131072, 8192, "text", has("z1")||has("reason"), vec!["low","medium","high"])
    } else if has("kimi") || has("moonshot") {
        (262144, 8192, "text", has("thinking")||has("k2"), vec!["low","medium","high"])
    } else if has("llama") && (has("vision") || has("-vl")) {
        (131072, 4096, "text_image", false, vec![])
    } else if has("llama") {
        (131072, 4096, "text", false, vec![])
    } else if has("mistral") || has("mixtral") {
        (131072, 8192, "text", false, vec![])
    } else if has("vl") || has("vision") || has("omni") || has("multimodal") {
        (131072, 8192, "text_image", false, vec![])
    } else if has("reason") || has("thinking") || has("-r1") {
        (65536, 8192, "text", true, vec!["low","medium","high"])
    } else {
        (32768, 4096, "text", false, vec![])
    };
    json!({
        "model": model, "ctx": ctx, "max_tokens": max_tokens,
        "modalities": modalities, "reasoning": reasoning,
        "efforts": if reasoning { json!(efforts) } else { json!([]) },
        "effort": if reasoning { "medium" } else { "" },
        "source": "内置预设（按模型名匹配，可改）"
    })
}

async fn api_cloud_guess(Json(body): Json<Value>) -> Json<Value> {
    let m = body["model"].as_str().unwrap_or("");
    if m.is_empty() { return Json(json!({"ok": false, "say": "先填模型名"})); }
    Json(json!({"ok": true, "profile": guess_profile(m)}))
}

/// 本地实例参数预设：按引擎/文件大小/显存估
fn guess_instance(size_gb: Option<f64>, vram_gb: f64, free_gb: f64) -> Value {
    let (ctx, ncmoe, gpu) = match size_gb {
        Some(s) if s <= 8.0 => (32768, -1, "gpu0"),
        Some(s) if s <= 16.0 => (32768, -1, "gpu0"),
        Some(s) if s <= 40.0 => (32768, 12, "gpu0"),
        Some(s) if s <= 90.0 => (16384, 20, "gpu0"),
        _ => (16384, 24, "gpu0"),
    };
    let kv = if vram_gb >= 20.0 { "int8" } else { "q8_0" };
    json!({
        "ctx": ctx, "ncmoe": ncmoe, "gpu": gpu, "kv": kv,
        "threads": std::thread::available_parallelism().map(|n| n.get() as u64).unwrap_or(8).min(12),
        "free_gb": free_gb,
        "note": "按权重大小与显存估算；点「一键优化」可在实测后调整"
    })
}

async fn api_instance_guess(Json(body): Json<Value>) -> Json<Value> {
    let f = body["model_file"].as_str().unwrap_or("");
    let size = std::fs::metadata(f).ok().map(|m| m.len() as f64 / 1e9);
    let vram = system::gpu_vram_gb();
    let free = system::free_vram_gb();
    Json(json!({"ok": true, "profile": guess_instance(size, vram, free), "size_gb": size}))
}


/// 记忆表所在仓库：Engram（DeepSeek/Hy4）或 PLE（Qwen3.5/3.8）
fn engram_repos(model: &str) -> Vec<&'static str> {
    if model.contains("hy4") {
        vec!["tencent/Hy4-flash", "jesdga/Hy4-flash-Basalt"]
    } else if model.contains("qwen3.8") || model.contains("qwen35") || model.contains("qwen3.5") {
        if model.contains("27b") {
            vec!["AxonZeta/Qwen3.8-27B-AZ-Focus-INT4", "AxonZeta/Qwen3.8-Flash-Next-AZ-Focus-INT4"]
        } else {
            vec!["AxonZeta/Qwen3.8-Flash-Next-AZ-Focus-INT4", "AxonZeta/Qwen3.8-27B-AZ-Focus-INT4"]
        }
    } else {
        vec!["deepseek-ai/DeepSeek-V4.1-Flash", "nvidia/DeepSeek-V4.1-Flash-1017-NVFP4", "jesdga/DeepSeek-V4.1-Flash-Basalt"]
    }
}

/// 读 HF 仓库文件列表：先 hf-mirror（国内），再 HF 直连，最后按下载设置走代理
async fn hf_model_json(repo: &str) -> Option<Value> {
    let urls = [
        format!("https://hf-mirror.com/api/models/{repo}?blobs=true"),
        format!("https://huggingface.co/api/models/{repo}?blobs=true"),
    ];
    for url in urls.iter() {
        if let Ok(r) = client().get(url).header("User-Agent", "MoeStrata").send().await {
            if r.status().is_success() {
                if let Ok(v) = r.json::<Value>().await { return Some(v); }
            }
        }
    }
    let cfg = assets::load_cfg();
    if !cfg.proxy.is_empty() {
        if let Ok(p) = reqwest::Proxy::all(&cfg.proxy) {
            if let Ok(c) = reqwest::Client::builder().timeout(Duration::from_secs(25)).proxy(p).build() {
                let url = format!("https://huggingface.co/api/models/{repo}?blobs=true");
                if let Ok(r) = c.get(&url).header("User-Agent", "MoeStrata").send().await {
                    if r.status().is_success() { if let Ok(v) = r.json::<Value>().await { return Some(v); } }
                }
            }
        }
    }
    None
}

/// 找可独立下载的记忆表文件：Engram 文件名带 engram，Qwen 的 PLE 在 ple-table/ 下
async fn engram_find_hits(model_file: &str) -> Vec<Value> {
    let model = model_file.to_lowercase();
    let is_qwen = model.contains("qwen3.8") || model.contains("qwen3.5") || model.contains("qwen35");
    let mut hits = vec![];
    for repo in engram_repos(&model) {
        let Some(v) = hf_model_json(repo).await else { continue };
        for s in v["siblings"].as_array().cloned().unwrap_or_default() {
            let f = s["rfilename"].as_str().unwrap_or("");
            let fl = f.to_lowercase();
            let want = if is_qwen {
                fl.starts_with("ple-table/") && fl.ends_with(".safetensors")
            } else {
                fl.contains("engram") && (fl.ends_with(".safetensors") || fl.ends_with(".bin")
                    || fl.ends_with(".gguf") || fl.ends_with(".pt"))
            };
            if !want { continue; }
            let size = s["size"].as_u64().or_else(|| s["lfs"]["size"].as_u64()).unwrap_or(0);
            hits.push(json!({"repo": repo, "file": f, "size": size,
                "url": format!("https://huggingface.co/{repo}/resolve/main/{f}")}));
        }
        if !hits.is_empty() { break; }
    }
    hits
}

/// 搜索 Engram/PLE 记忆表：返回可下载的独立文件（国内镜像可达时直接给镜像地址）
async fn api_engram_find(Json(body): Json<Value>) -> Json<Value> {
    let model_file = body["model_file"].as_str().unwrap_or("");
    let hits = engram_find_hits(model_file).await;
    let bytes: u64 = hits.iter().map(|h| h["size"].as_u64().unwrap_or(0)).sum();
    Json(json!({"ok": true, "hits": hits, "count": hits.len(), "bytes": bytes,
        "note": if hits.is_empty() { "没有找到可独立下载的 Engram/PLE 文件；需要官方 checkpoint 整套转换" } else { "" }}))
}

fn fmt_bytes(n: u64) -> String {
    if n >= 1 << 30 { format!("{:.1} GiB", n as f64 / (1u64 << 30) as f64) }
    else { format!("{:.0} MiB", n as f64 / 1048576.0) }
}

/// 写一条调优日志（可顺带更新当前阶段）
async fn tune_ev(app: &Arc<App>, key: &str, current: Option<String>, msg: String) {
    let mut m = app.tune.lock().await;
    let mut base = m.get(key).cloned().unwrap_or(json!({"log":[]}));
    if let Some(c) = current {
        if let Some(o) = base.as_object_mut() { o.insert("current".into(), json!(c)); }
    }
    if let Some(arr) = base["log"].as_array_mut() {
        arr.push(json!({"t": unix_secs(), "msg": msg}));
    }
    m.insert(key.to_string(), base);
}

/// 单个记忆表文件的源：魔搭 → hf-mirror → HF 直连，都不可达再按下载设置走代理
async fn pick_mem_source(repo: &str, file: &str) -> Option<(String, String, u64)> {
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().ok()?;
    let f = urlencoding(file);
    let cands: Vec<(String, String)> = vec![
        ("modelscope".into(), format!("https://www.modelscope.cn/models/{repo}/resolve/master/{f}")),
        ("hf-mirror".into(), format!("https://hf-mirror.com/{repo}/resolve/main/{f}")),
        ("huggingface".into(), format!("https://huggingface.co/{repo}/resolve/main/{f}")),
    ];
    for (name, url) in cands {
        let Ok(r) = cli.head(&url).header("User-Agent", "MoeStrata").send().await else { continue };
        if !r.status().is_success() { continue; }
        let len = r.headers().get("content-length").and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
        if len == 0 || ct.contains("text/html") || ct.contains("application/json") { continue; }
        return Some((name, url, len));
    }
    let cfg = assets::load_cfg();
    if !cfg.proxy.is_empty() {
        if let Ok(p) = reqwest::Proxy::all(&cfg.proxy) {
            if let Ok(c) = reqwest::Client::builder().timeout(Duration::from_secs(15)).proxy(p).build() {
                let url = format!("https://huggingface.co/{repo}/resolve/main/{f}");
                if let Ok(r) = c.head(&url).header("User-Agent", "MoeStrata").send().await {
                    if r.status().is_success() {
                        let len = r.headers().get("content-length").and_then(|v| v.to_str().ok())
                            .and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
                        let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
                        if len > 0 && !ct.contains("text/html") && !ct.contains("application/json") {
                            return Some(("proxy-hf".into(), url, len));
                        }
                    }
                }
            }
        }
    }
    None
}

fn mem_url_for(src: &str, repo: &str, file: &str) -> String {
    let f = urlencoding(file);
    match src {
        "modelscope" => format!("https://www.modelscope.cn/models/{repo}/resolve/master/{f}"),
        "hf-mirror" => format!("https://hf-mirror.com/{repo}/resolve/main/{f}"),
        _ => format!("https://huggingface.co/{repo}/resolve/main/{f}"),
    }
}

/// 把分片逐片提交到统一下载队列（「下载」页可见、可暂停/取消），落盘到 dest_root
async fn run_mem_shards(app: &Arc<App>, key: &str, table_id: &str, label: &str, repo: &str,
    files: &[(String, u64)], dest_root: &std::path::Path) -> (usize, u64) {
    let n = files.len() as u64;
    let total_bytes: u64 = files.iter().map(|(_, s)| *s).sum();
    tune_set(app, key, json!({"done": 0, "total": n, "bytes": 0, "bytes_total": total_bytes,
        "dir": dest_root.display().to_string()})).await;
    let mut src: Option<String> = None;
    let (mut done, mut sum) = (0u64, 0u64);
    for (i, (file, size)) in files.iter().enumerate() {
        let rel = format!("{table_id}/{file}");
        let dst = dest_root.join(&rel);
        if let Ok(md) = std::fs::metadata(&dst) {
            if md.len() > 0 && (*size == 0 || md.len() == *size) {
                done += 1; sum += md.len();
                tune_set(app, key, json!({"done": done, "bytes": sum})).await;
                continue;
            }
        }
        if src.is_none() { src = pick_mem_source(repo, file).await.map(|(name, _, _)| name); }
        let Some(src_name) = src.clone() else {
            tune_ev(app, key, None, format!("✕ 找不到下载源：{}", file)).await;
            done += 1;
            tune_set(app, key, json!({"done": done})).await;
            continue;
        };
        let url = mem_url_for(&src_name, repo, file);
        tune_ev(app, key, Some(format!("下载记忆表 {}/{}", i + 1, n)),
            format!("[{}/{}] {}（源：{}）", i + 1, n, file, src_name)).await;
        let id = assets::start_at(app.jobs.clone(), "engram".into(), rel, url,
            dest_root.to_path_buf(), Some(format!("{} · {}", label, file))).await;
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let st = {
                let m = app.jobs.lock().await;
                m.get(&id).map(|j| (j.state.clone(), j.done, j.total))
            };
            let Some((state, jdone, jtotal)) = st else {
                done += 1; break;
            };
            tune_set(app, key, json!({"bytes": sum + jdone, "bytes_total": total_bytes.max(jtotal)})).await;
            if matches!(state.as_str(), "done" | "failed" | "cancelled") {
                if state == "done" { sum += if *size > 0 { *size } else { jdone }; }
                else { tune_ev(app, key, None, format!("✕ {}：{}", file, state)).await; }
                done += 1;
                tune_set(app, key, json!({"done": done, "bytes": sum})).await;
                break;
            }
        }
    }
    (done as usize, sum)
}

/// 深度调优前确保 Engram/PLE 记忆表就位：已内置则跳过，缺失则提交到下载队列并等完成
async fn setup_memory_table(app: &Arc<App>, id: &str, inst: &Instance) {
    let info = tuner::engram_info(&inst.model_file, &inst.engine);
    let kind = match info["kind"].as_str().unwrap_or("engram") {
        "ple" => "PLE", "engram+ple" => "Engram/PLE", _ => "Engram",
    };
    if info["present"].as_bool() == Some(true) {
        tune_ev(app, id, None, format!("记忆表已内置（{}），无需下载", kind)).await;
        return;
    }
    if info["supported"].as_bool() != Some(true) {
        tune_ev(app, id, None, format!("记忆表不可用：{}", info["reason"].as_str().unwrap_or("该模型不支持"))).await;
        return;
    }
    tune_ev(app, id, Some("下载记忆表".into()),
        format!("开始下载 {} 记忆表（魔搭/hf-mirror 优先，均不可达再走代理）", kind)).await;
    let hits = engram_find_hits(&inst.model_file).await;
    if hits.is_empty() {
        tune_ev(app, id, None, "没找到可下载的记忆表文件；需要官方 checkpoint 重建".into()).await;
        return;
    }
    let repo = hits[0]["repo"].as_str().unwrap_or("").to_string();
    let files: Vec<(String, u64)> = hits.iter().map(|h| (
        h["file"].as_str().unwrap_or("").to_string(), h["size"].as_u64().unwrap_or(0)
    )).filter(|(f, _)| !f.is_empty()).collect();
    let total: u64 = files.iter().map(|(_, s)| *s).sum();
    let dir = std::path::Path::new(&inst.model_file).parent()
        .unwrap_or(std::path::Path::new("/data")).join("engram-dl");
    tune_ev(app, id, Some("下载记忆表".into()),
        format!("找到 {} 个分片（{}），存到 {}", files.len(), fmt_bytes(total), dir.display())).await;
    let table_id = format!("{}-memory", inst.id);
    let (ok, got) = run_mem_shards(app, id, &table_id, kind, &repo, &files, &dir).await;
    tune_ev(app, id, Some("下载完成".into()),
        format!("记忆表分片就绪：{}/{}，{}，位于 {}", ok, files.len(), fmt_bytes(got), dir.display())).await;
}

/// 合并写入调优/下载状态（按 key）
async fn tune_set(app: &Arc<App>, key: &str, patch: Value) {
    let mut m = app.tune.lock().await;
    let mut base = m.get(key).cloned().unwrap_or(json!({"log":[]}));
    if let (Some(b), Some(p)) = (base.as_object_mut(), patch.as_object()) {
        for (k, v) in p { b.insert(k.clone(), v.clone()); }
    }
    m.insert(key.to_string(), base);
}

/// 独立下载缺失的 Engram/PLE 记忆表（提交到下载队列，进度同步到弹层）
async fn run_mem_download(app: Arc<App>, key: String, inst: Instance) {
    let info = tuner::engram_info(&inst.model_file, &inst.engine);
    let kind = match info["kind"].as_str().unwrap_or("engram") {
        "ple" => "PLE", "engram+ple" => "Engram/PLE", _ => "Engram",
    };
    let hits = engram_find_hits(&inst.model_file).await;
    if hits.is_empty() {
        tune_ev(&app, &key, Some("失败".into()), "没找到可下载的记忆表文件；需要官方 checkpoint 重建".into()).await;
        tune_set(&app, &key, json!({"phase":"failed","say":"没有可独立下载的记忆表文件"})).await;
        return;
    }
    let repo = hits[0]["repo"].as_str().unwrap_or("").to_string();
    let files: Vec<(String, u64)> = hits.iter().map(|h| (
        h["file"].as_str().unwrap_or("").to_string(), h["size"].as_u64().unwrap_or(0)
    )).filter(|(f, _)| !f.is_empty()).collect();
    let total_bytes: u64 = files.iter().map(|(_, s)| *s).sum();
    let dir = std::path::Path::new(&inst.model_file).parent()
        .unwrap_or(std::path::Path::new("/data")).join("engram-dl");
    let table_id = format!("{}-memory", inst.id);
    tune_set(&app, &key, json!({"total": files.len(), "bytes_total": total_bytes, "dir": dir.display().to_string()})).await;
    tune_ev(&app, &key, Some("下载记忆表".into()),
        format!("找到 {} 个 {} 分片（{}），存到 {}", files.len(), kind, fmt_bytes(total_bytes), dir.display())).await;
    let (ok, got) = run_mem_shards(&app, &key, &table_id, kind, &repo, &files, &dir).await;
    let say = format!("记忆表分片就绪：{}/{}，{}，位于 {}", ok, files.len(), fmt_bytes(got), dir.display());
    tune_ev(&app, &key, Some("完成".into()), say.clone()).await;
    tune_set(&app, &key, json!({"phase":"done","say":say})).await;
}

/// 立即下载缺失的记忆表（不等调优）
async fn api_engram_fetch(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let Some(inst) = app.instances.lock().await.iter().find(|x| x.id == id).cloned() else {
        return Json(json!({"ok":false,"say":"没有这个实例"}));
    };
    let info = tuner::engram_info(&inst.model_file, &inst.engine);
    if info["present"].as_bool() == Some(true) {
        return Json(json!({"ok":true,"already":true,"say":"记忆表已内置"}));
    }
    if info["supported"].as_bool() != Some(true) {
        return Json(json!({"ok":false,"say": info["reason"].as_str().unwrap_or("该模型不支持")}));
    }
    let key = format!("engram-dl:{id}");
    {
        let mut m = app.tune.lock().await;
        if m.get(&key).and_then(|v| v["phase"].as_str()) == Some("running") {
            return Json(json!({"ok":true,"already":true}));
        }
        m.insert(key.clone(), json!({"phase":"running","done":0,"total":0,"bytes":0,"bytes_total":0,
            "current":"准备中","started":unix_secs(),"log":[]}));
    }
    let app2 = app.clone();
    let key2 = key.clone();
    let inst2 = inst.clone();
    tokio::spawn(async move { run_mem_download(app2, key2, inst2).await; });
    Json(json!({"ok":true,"started":true}))
}

async fn api_engram_fetch_status(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let key = format!("engram-dl:{}", q.get("id").cloned().unwrap_or_default());
    Json(app.tune.lock().await.get(&key).cloned().unwrap_or(json!({"phase":"idle"})))
}



/// 用官方 checkpoint 重建带 Engram 的 .basalt（后台任务）
async fn api_engram_repack(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let checkpoint = body["checkpoint"].as_str().unwrap_or("").trim().to_string();
    let out = body["out"].as_str().unwrap_or("").trim().to_string();
    if checkpoint.is_empty() { return Json(json!({"ok":false,"say":"请填写 checkpoint 目录"})); }
    if !std::path::Path::new(&checkpoint).is_dir() { return Json(json!({"ok":false,"say":"目录不存在"})); }
    let Some(inst) = app.instances.lock().await.iter().find(|x| x.id == id).cloned() else {
        return Json(json!({"ok":false,"say":"没有这个实例"}));
    };
    let lname = inst.model_file.to_lowercase();
    let is_qwen = lname.contains("qwen3.8") || lname.contains("qwen35") || lname.contains("qwen3.5");
    let pdir = std::path::Path::new(&checkpoint);
    let table_dir = pdir.join("ple-table").is_dir()
        || pdir.file_name().map(|n| n == "ple-table").unwrap_or(false)
        || checkpoint.contains("engram-dl");
    let attach = is_qwen && table_dir;
    if attach {
        let info = tuner::engram_info(&inst.model_file, &inst.engine);
        if info["present"].as_bool() == Some(true) {
            return Json(json!({"ok":false,"say":"这个包已经内置 PLE，不需要合并"}));
        }
    }
    let out = if attach {
        inst.model_file.clone()
    } else if out.is_empty() {
        inst.model_file.trim_end_matches(".basalt").to_string() + "-engram.basalt"
    } else { out };
    let script = if attach { moe_home().join("tools/ple_attach.py").to_string_lossy().to_string() }
                 else { "/data/apps/basalt/tools/convert/convert.py".to_string() };
    if !std::path::Path::new(&script).exists() { return Json(json!({"ok":false,"say":"找不到转换脚本"})); }
    if attach {
        // 原地追加段：先停实例，避免改到正在读的文件
        let _ = api_stop(State(app.clone()), AxPath(id.clone())).await;
        tokio::time::sleep(Duration::from_millis(700)).await;
    }
    let key = format!("engram:{id}");
    {
        let mut m = app.tune.lock().await;
        m.insert(key.clone(), json!({"phase":"running","done":0,"total":0,"started":unix_secs(),"log":[]}));
    }
    let app2 = app.clone(); let key2 = key.clone(); let out2 = out.clone();
    let mut args = vec!["python3".to_string(), script.to_string()];
    if attach {
        args.push("--pack".into()); args.push(inst.model_file.clone());
        args.push("--dir".into()); args.push(checkpoint.clone());
        args.push("--undo-dir".into());
        args.push(paths::home().join("tuning").join(format!("ple-undo-{id}-{}", chrono_now())).to_string_lossy().to_string());
        args.push("--workers".into()); args.push("8".into());
    } else {
        if !is_qwen { // DeepSeek/Hy4：从现有包借其余 section
            args.push("--sections-from".into()); args.push(inst.model_file.clone());
        }
        args.push("--checkpoint".into()); args.push(checkpoint.clone());
        if !is_qwen { args.push("--stream-shards".into()); }
        args.push("--out".into()); args.push(out.clone());
        args.push("--name".into());
        args.push(format!("{} +{}", if inst.name.is_empty() { inst.id.clone() } else { inst.name.clone() },
            if is_qwen { "PLE" } else { "Engram" }));
    }
    let attach2 = attach;
    let model2 = inst.model_file.clone();
    tokio::spawn(async move {
        use tokio::io::{AsyncBufReadExt, BufReader};
        let mut cmd = tokio::process::Command::new(&args[0]);
        cmd.args(&args[1..]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        let mut child = match cmd.spawn() { Ok(c) => c, Err(e) => {
            let mut m = app2.tune.lock().await;
            m.insert(key2.clone(), json!({"phase":"failed","say":e.to_string()})); return; } };
        let mut lines = vec![];
        if let Some(stderr) = child.stderr.take() {
            let mut r = BufReader::new(stderr).lines();
            let mut out_lines = child.stdout.take().map(|o| BufReader::new(o).lines());
            loop {
                let line = tokio::select! {
                    l = r.next_line() => l.ok().flatten(),
                    l = async { match out_lines.as_mut() { Some(o) => o.next_line().await.ok().flatten(), None => None } } => l,
                };
                let Some(l) = line else { break };
                lines.push(l.clone());
                if lines.len() > 400 { lines.remove(0); }
                let mut m = app2.tune.lock().await;
                let mut base = m.get(&key2).cloned().unwrap_or(json!({}));
                if let Some(arr) = base["log"].as_array_mut() { arr.push(json!({"t": unix_secs(), "msg": l})); }
                m.insert(key2.clone(), base);
            }
        }
        let status = child.wait().await.map(|s| s.success()).unwrap_or(false);
        let mut m = app2.tune.lock().await;
        let started = m.get(&key2).and_then(|v| v["started"].as_u64()).unwrap_or(unix_secs());
        let say = if status {
            if attach2 { "已合并进模型包（原地追加 ple 段），重启实例生效" } else { "重建完成" }
        } else if attach2 { "合并失败，看日志最后几行" } else { "转换失败，看日志最后几行" };
        m.insert(key2.clone(), json!({"phase": if status { "done" } else { "failed" },
            "out": if attach2 { model2.clone() } else { out2 }, "inplace": attach2,
            "elapsed": unix_secs().saturating_sub(started), "log": lines, "say": say}));
    });
    Json(json!({"ok":true,"started":true,"out": out}))
}

async fn api_engram_repack_status(State(app): State<Arc<App>>, Query(q): Query<std::collections::HashMap<String,String>>) -> Json<Value> {
    let key = format!("engram:{}", q.get("id").cloned().unwrap_or_default());
    let m = app.tune.lock().await;
    Json(m.get(&key).cloned().unwrap_or(json!({"phase":"idle"})))
}

async fn api_memory_priv(Json(body): Json<Value>) -> Json<Value> {
    let pw = body["password"].as_str().unwrap_or("").to_string();
    if pw.is_empty() {
        // 没给密码：先试免密，拿不到就告诉前端要授权
        let res = tokio::task::spawn_blocking(system::memory_detail).await;
        return match res {
            Ok(v) if v["ok"] == true => Json(v),
            Ok(v) => Json(v),
            Err(e) => Json(json!({"ok": false, "say": format!("读取失败：{e}")})),
        };
    }
    let res = tokio::task::spawn_blocking(move || system::dmidecode_with_password(&pw)).await;
    match res {
        Ok(v) => {
            if v["ok"] == true { system::merge_sticks(v["sticks"].clone()); }
            Json(v)
        }
        Err(e) => Json(json!({"ok": false, "say": format!("读取失败：{e}")})),
    }
}

async fn api_memory_priv_old() -> Json<Value> {
    let res = tokio::task::spawn_blocking(system::memory_detail).await;
    match res {
        Ok(v) => Json(v),
        Err(e) => Json(json!({"ok": false, "say": format!("读取失败：{e}")})),
    }
}

async fn api_debug(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let msg = q.get("msg").cloned().unwrap_or_default();
    let path = "/tmp/moestrata-ui.log";
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{msg}");
    }
    Json(json!({"ok": true}))
}


/// 引擎速度：按两次 /metrics 计数差算速率（与 strata 的 decode_tok_s 同思路），带 1 秒缓存
async fn engine_speeds(app: Arc<App>) -> Value {
    let cli = reqwest::Client::builder().timeout(Duration::from_millis(1500)).build().unwrap();
    let list = app.instances.lock().await.clone();
    let mut out = app.speed.lock().await;
    let now = std::time::Instant::now();
    let mut result = serde_json::Map::new();
    for inst in list {
        if inst.url.is_empty() { continue; }
        let Ok(r) = cli.get(format!("{}/metrics", inst.url.trim_end_matches('/'))).send().await else { continue };
        let Ok(t) = r.text().await else { continue };
        // 不同引擎的指标名不一样（llama.cpp / basalt / prism / vllm），按后缀模糊匹配
        let grab = |names: &[&str]| -> Option<f64> {
            t.lines().filter(|l| !l.starts_with('#'))
                .find_map(|l| {
                    let mut it = l.split_whitespace();
                    let n = it.next()?.split('{').next()?;
                    let v = it.next()?.parse::<f64>().ok()?;
                    if names.iter().any(|x| n.ends_with(x) || n.contains(x)) { Some(v) } else { None }
                })
        };
        if let Some(old) = out.get(&inst.id) {
            // 实时结果一直保留：模型不输出时显示上一次的速度，直到下一次生成结束才更新
            if old["live"].as_bool().unwrap_or(false) {
                result.insert(inst.id.clone(), old.clone());
                continue;
            }
        }
        let dec = grab(&["tokens_predicted_total", "generation_tokens_total", "num_generated_tokens_total"]).unwrap_or(0.0);
        let pre = grab(&["prompt_tokens_total", "prefill_tokens_total", "num_prompt_tokens_total"]).unwrap_or(0.0);
        let ttft = grab(&["time_to_first_token_seconds", "ttft_seconds", "first_token_time"]);
        let mut decode_tps = 0.0; let mut prefill_tps = 0.0;
        if let Some(old) = out.get(&inst.id) {
            let pd = old["dec"].as_f64().unwrap_or(dec);
            let pp = old["pre"].as_f64().unwrap_or(pre);
            let pts = old["ts"].as_u64().unwrap_or(0) as f64;
            let dt = (unix_secs() as f64 - pts).max(0.2);
            decode_tps = ((dec - pd) / dt).max(0.0);
            prefill_tps = ((pre - pp) / dt).max(0.0);
        }
        let v = json!({"dec": dec, "pre": pre, "ts": unix_secs(),
            "decode_tps": (decode_tps*10.0).round()/10.0,
            "prefill_tps": (prefill_tps*10.0).round()/10.0,
            "ttft": ttft, "ttft_ok": ttft.is_some()});
        out.insert(inst.id.clone(), v.clone());
        result.insert(inst.id.clone(), json!({"decode_tps": v["decode_tps"], "prefill_tps": v["prefill_tps"],
            "ttft": v["ttft"], "ttft_ok": v["ttft_ok"], "dec": dec, "pre": pre, "ts": unix_secs()}));
    }
    let _ = now;
    Value::Object(result)
}

fn unix_secs() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

async fn no_store(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut res = next.run(req).await;
    res.headers_mut().insert(header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-store, no-cache, must-revalidate, max-age=0"));
    res
}

async fn api_file_preview(Query(q): Query<HashMap<String, String>>) -> Response {
    let path = q.get("path").cloned().unwrap_or_default();
    let p = std::path::Path::new(&path);
    if !agent_path_ok(p) { return (StatusCode::FORBIDDEN, "forbidden").into_response(); }
    let Ok(bytes) = std::fs::read(p) else { return (StatusCode::NOT_FOUND, "not found").into_response(); };
    let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    let ct = match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "webp" => "image/webp", "gif" => "image/gif",
        "mp4" => "video/mp4", "webm" => "video/webm",
        _ => "text/plain; charset=utf-8",
    };
    Response::builder().status(StatusCode::OK).header(header::CONTENT_TYPE, ct)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from(bytes)).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn api_file(Query(q): Query<HashMap<String, String>>) -> Response {
    let path = q.get("path").cloned().unwrap_or_default();
    let p = std::path::Path::new(&path);
    if !agent_path_ok(p) { return (StatusCode::FORBIDDEN, "forbidden").into_response(); }
    let Ok(bytes) = std::fs::read(p) else { return (StatusCode::NOT_FOUND, "not found").into_response(); };
    let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    let ct = match ext.as_str() {
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "webp" => "image/webp",
        "gif" => "image/gif", "mp4" => "video/mp4", "webm" => "video/webm",
        "mp3" => "audio/mpeg", "wav" => "audio/wav", "pdf" => "application/pdf",
        "txt" | "md" | "json" | "log" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };
    Response::builder().status(StatusCode::OK).header(header::CONTENT_TYPE, ct)
        .body(Body::from(bytes)).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn path_allowed(p: &std::path::Path) -> bool {
    let s = p.to_string_lossy();
    (s.starts_with("/home/") || s.starts_with("/data/"))
        && !s.contains("/.") 
}
async fn api_fs_browse(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home".into());
    let raw = q.get("path").cloned().filter(|x| !x.is_empty()).unwrap_or(home);
    let Ok(canon) = std::path::Path::new(&raw).canonicalize() else {
        return Json(json!({"ok": false, "say": "文件夹不存在"}));
    };
    if !path_allowed(&canon) {
        return Json(json!({"ok": false, "say": "只能选择 /home 或 /data 下的文件夹"}));
    }
    let mut dirs: Vec<Value> = vec![];
    if let Ok(rd) = std::fs::read_dir(&canon) {
        let mut items: Vec<(String, std::path::PathBuf)> = vec![];
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if e.path().is_dir() { items.push((name, e.path())); }
        }
        items.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        for (name, path) in items.into_iter().take(200) {
            dirs.push(json!({"name": name, "path": path.to_string_lossy()}));
        }
    }
    Json(json!({"ok": true, "path": canon.to_string_lossy(),
        "parent": canon.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
        "name": canon.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        "dirs": dirs}))
}
async fn api_fs_mkdir(Json(b): Json<Value>) -> Json<Value> {
    let parent = b["parent"].as_str().unwrap_or("");
    let name = b["name"].as_str().unwrap_or("").trim();
    let Ok(canon) = std::path::Path::new(parent).canonicalize() else {
        return Json(json!({"ok": false, "say": "父目录不存在"}));
    };
    if !path_allowed(&canon) || !canon.is_dir() { return Json(json!({"ok": false, "say": "只能在这里建文件夹"})); }
    if name.is_empty() || name.contains('/') || name.contains("..") || name.starts_with('.') {
        return Json(json!({"ok": false, "say": "名字不合法"}));
    }
    let p = canon.join(name);
    if p.exists() { return Json(json!({"ok": false, "say": "同名文件或文件夹已存在"})); }
    match std::fs::create_dir(&p) {
        Ok(_) => Json(json!({"ok": true, "path": p.to_string_lossy(), "name": name})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}
async fn api_workspace_link(Json(b): Json<Value>) -> Json<Value> {
    let raw = b["path"].as_str().unwrap_or("");
    let Ok(canon) = std::path::Path::new(raw).canonicalize() else {
        return Json(json!({"ok": false, "say": "文件夹不存在"}));
    };
    if !canon.is_dir() { return Json(json!({"ok": false, "say": "不是文件夹"})); }
    if !path_allowed(&canon) { return Json(json!({"ok": false, "say": "只能选择 /home 或 /data 下的文件夹"})); }
    let root = crate::paths::home().join("workspace");
    let _ = std::fs::create_dir_all(&root);
    if canon.starts_with(&root) { return Json(json!({"ok": false, "say": "不能把工作区自己当作工作区"})); }
    let name: String = canon.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let name: String = name.replace('/', "").replace('\\', "").chars().take(60).collect();
    if name.is_empty() { return Json(json!({"ok": false, "say": "文件夹名不可用"})); }
    let link = root.join(&name);
    if link.exists() {
        let same = link.canonicalize().map(|c| c == canon).unwrap_or(false);
        if same { return Json(json!({"ok": true, "name": name, "path": link.to_string_lossy()})); }
        return Json(json!({"ok": false, "say": format!("已存在同名工作区「{name}」，请换一个文件夹或先删掉旧工作区")}));
    }
    #[cfg(unix)]
    {
        if let Err(e) = std::os::unix::fs::symlink(&canon, &link) {
            return Json(json!({"ok": false, "say": e.to_string()}));
        }
    }
    #[cfg(not(unix))]
    { return Json(json!({"ok": false, "say": "当前平台暂不支持链接文件夹"})); }
    Json(json!({"ok": true, "name": name, "path": link.to_string_lossy(), "target": canon.to_string_lossy()}))
}
async fn api_workspaces() -> Json<Value> {
    let root = crate::paths::home().join("workspace");
    let _ = std::fs::create_dir_all(&root);
    let mut list = vec![json!({"name": "默认工作区", "path": root.to_string_lossy()})];
    if let Ok(rd) = std::fs::read_dir(&root) {
        let mut names: Vec<String> = rd.flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string()).collect();
        names.sort();
        for n in names {
            list.push(json!({"name": n, "path": root.join(&n).to_string_lossy()}));
        }
    }
    Json(json!({"ok": true, "root": root.to_string_lossy(), "workspaces": list}))
}
async fn api_workspace_create(Json(body): Json<Value>) -> Json<Value> {
    let name = body["name"].as_str().unwrap_or("").trim().to_string();
    if name.is_empty() || name.contains('/') || name.contains("..") { return Json(json!({"ok": false, "say": "名字不合法"})); }
    let p = crate::paths::home().join("workspace").join(&name);
    match std::fs::create_dir_all(&p) {
        Ok(_) => Json(json!({"ok": true, "name": name, "path": p.to_string_lossy()})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}
async fn api_workspace_list(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let root = crate::paths::home().join("workspace");
    let _ = std::fs::create_dir_all(&root);
    let ws = q.get("ws").cloned().unwrap_or_default();
    if ws.contains('/') || ws.contains("..") || ws.contains('\\') {
        return Json(json!({"ok": false, "say": "工作区名不合法"}));
    }
    let base = if ws.is_empty() || ws == "默认工作区" { root.clone() } else { root.join(&ws) };
    let _ = std::fs::create_dir_all(&base);
    let mut out = vec![];
    fn walk(dir: &std::path::Path, base: &std::path::Path, depth: usize, out: &mut Vec<Value>) {
        if depth > 3 || out.len() > 300 { return; }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path(); let md = e.metadata().ok();
            if let Some(m) = &md {
                let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().to_string();
                if m.is_dir() {
                    out.push(json!({"name": e.file_name().to_string_lossy(), "path": p.to_string_lossy(), "rel": rel, "dir": true}));
                    if depth < 3 { walk(&p, base, depth + 1, out); }
                } else {
                    out.push(json!({"name": e.file_name().to_string_lossy(), "path": p.to_string_lossy(), "rel": rel, "dir": false, "bytes": m.len()}));
                }
            }
        }
    }
    walk(&base, &base, 0, &mut out);
    let dirs: Vec<String> = std::fs::read_dir(&root).ok().map(|rd| rd.flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    Json(json!({"ok": true, "root": base.to_string_lossy(), "ws": if ws.is_empty() { "默认工作区".to_string() } else { ws }, "items": out, "dirs": dirs}))
}

async fn api_system_live(State(app): State<Arc<App>>) -> Json<Value> {
    let mut v = system::live();
    v["engines"] = engine_speeds(app).await;
    Json(v)
}

async fn api_system(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let force = q.get("refresh").map(|v| v == "1").unwrap_or(false);
    let cached = tokio::task::spawn_blocking(move || system::report_cached(force)).await
        .unwrap_or_else(|e| json!({"cached": false, "error": e.to_string(), "data": null}));
    Json(cached)
}

async fn api_advisor_context(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").cloned().unwrap_or_default();
    let list = app.instances.lock().await.clone();
    let inst = list.into_iter().find(|x| x.id == id).unwrap_or_default();
    let mut facts = system::report();
    facts["instance"] = json!({"id": inst.id, "engine": inst.engine, "ctx": inst.ctx, "kv": inst.kv,
        "ncmoe": inst.ncmoe, "ubatch": inst.ubatch, "threads": inst.threads,
        "thinking": inst.thinking, "vision": inst.vision, "url": inst.url,
        "memory_table": inst.memory_table});
    facts["engram"] = tuner::engram_info(&inst.model_file, &inst.engine);
    if !inst.url.is_empty() {
        let h = health_of(&inst.url).await;
        facts["engine_health"] = h;
    }
    Json(json!({"ok": true, "guide": advisor::GUIDE, "context": advisor::context_json(&inst, &facts)}))
}

/// AI 顾问：独立会话，不碰普通对话；后端可以是本机实例，也可以是云端 OpenAI 兼容地址。
async fn api_advisor_chat(State(app): State<Arc<App>>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let target = body["target"].as_str().unwrap_or("").to_string();      // 实例 id
    let cloud = body["cloud"].as_str().unwrap_or("").to_string();        // 云端 provider id
    let msgs = body["messages"].clone();

    let (url, model, key) = if !cloud.is_empty() {
        let list = load_cloud();
        let Some(c) = list.into_iter().find(|c| c.id == cloud) else {
            return (StatusCode::NOT_FOUND, Json(json!({"error": "没有这个云端 provider"}))).into_response();
        };
        (format!("{}/chat/completions", c.base_url.trim_end_matches('/')), c.model, c.api_key)
    } else {
        let list = app.instances.lock().await.clone();
        let Some(inst) = list.into_iter().find(|x| x.id == target) else {
            return (StatusCode::NOT_FOUND, Json(json!({"error": "没有这个实例"}))).into_response();
        };
        let m = served_model(&inst.url).await.unwrap_or_else(|| inst.id.clone());
        (format!("{}/v1/chat/completions", inst.url.trim_end_matches('/')), m, String::new())
    };

    let mut facts = system::report();
    if let Some(inst) = app.instances.lock().await.iter().find(|x| x.id == target) {
        facts["instance"] = json!({"id": inst.id, "engine": inst.engine, "ctx": inst.ctx,
            "kv": inst.kv, "ncmoe": inst.ncmoe, "ubatch": inst.ubatch, "threads": inst.threads,
            "thinking": inst.thinking, "vision": inst.vision});
        if !inst.url.is_empty() { facts["engine_health"] = health_of(&inst.url).await; }
    }
    let system = format!("{}\n\n【机器事实】\n{}", advisor::GUIDE, serde_json::to_string_pretty(&facts).unwrap_or_default());
    let mut messages = vec![json!({"role": "system", "content": system})];
    if let Some(arr) = msgs.as_array() { messages.extend(arr.iter().cloned()); }

    let payload = json!({"model": model, "messages": messages, "stream": true, "max_tokens": 3072,
        // 本地小模型常把预算烧在思考上：默认关思考，让正文出来
        "chat_template_kwargs": {"enable_thinking": false},
        "reasoning_effort": "low"});
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(900)).build().unwrap();
    let mut req = cli.post(&url).json(&payload);
    if !key.is_empty() { req = req.header("Authorization", format!("Bearer {key}")); }
    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => return (StatusCode::BAD_GATEWAY, Json(json!({"error": e.to_string()}))).into_response(),
    };
    if !resp.status().is_success() {
        let code = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return (code, Json(json!({"error": text}))).into_response();
    }
    stream_out(resp, 12).await
}



// ---------------------------------------------------------------- AI 辅助深度调优

/// 喂给 AI 的「引擎运行规则」：basalt 的配置面与硬约束
fn ai_engine_rules() -> String {
    r#"basalt 配置（version 2，版本以实际安装为准）：
- models[]：model、alias、gpu（0/1/0,1/all）、gpu-mode（peer|split|tensor，仅 ≥2 卡可用）、
  kv（fp8|int8|q4_0|k8v4，按架构支持）、max-context、vision（off|dynamic|cpu|gpu0/gpu1）、fit-max-tokens、parallel。
- engine：idle-sleep、resident-experts、vram-reserve-mib、resident-budget-gib、ram-reserve-mib、
  prompt-cache-every、conversation-cache-mib/slots/disk-mib/recheck、relaxed-drafting、expert-profile-save。
- server：host、port、cors-origin（必须显式）。
硬约束：
- qwen4exp（Qwen3.8-Flash-Next）把 per_layer_token_embd.weight（PLE）当架构必需项；缺表无法启动。
  PLE 由 --ple-row-cache（默认 1048576 行）、--ple-io direct|ram、--ple-inflight（默认 256）控制读取，
  这些是 CLI 参数，不在 config 文件里。
- 单卡不能设 gpu-mode；kv 超出模型支持会直接启动失败；max-context 有 elastic KV 上限（本机实测 532480 格）。
- 显存里 expert cache 与 KV 共享：ctx 拉满会把专家挤出显存，解码会掉到 40 tok/s 以下。
- 常见可调字段（本调优器会实测）：ubatch、batch、threads、kv、ncmoe、ctx。
- 本地 16 GB 卡经验：ctx 32k–64k + int8 KV 比 256k + q4_0 稳；线程取物理核附近；ub 过高会踩内核慢路径。
"#.to_string()
}

fn strip_html(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c { '<' => in_tag = true, '>' => in_tag = false, _ if !in_tag => out.push(c), _ => {} }
    }
    out.replace("&amp;", "&").replace("&quot;", "\"").replace("&#39;", "'")
        .replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ")
        .split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Bing 网页检索（无需 key）：取标题、链接、摘要。失败返回空。
async fn web_search_bing(q: &str, n: usize) -> Vec<Value> {
    let url = format!("https://www.bing.com/search?q={}&setlang=zh-CN&cc=cn", urlencoding(q));
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(15))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0 Safari/537.36")
        .build().unwrap();
    let html = match cli.get(&url).header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.6").send().await {
        Ok(r) if r.status().is_success() => r.text().await.unwrap_or_default(),
        _ => return vec![],
    };
    let mut out = vec![];
    let mut rest: &str = &html;
    while out.len() < n {
        let Some(i) = rest.find("class=\"b_algo\"") else { break };
        let end = (i + 12000).min(rest.len());
        let seg = match rest.get(i..end) { Some(x) => x, None => break };
        let mut title = String::new(); let mut link = String::new(); let mut snip = String::new();
        if let Some(h) = seg.find("<h2") {
            if let Some(after) = seg.get(h..) {
                if let Some(hi) = after.find("href=\"") {
                    if let Some(u) = after.get(hi + 6..) {
                        let e = u.find('"').unwrap_or(0);
                        link = u[..e].to_string();
                        if let Some(gt) = u.get(e..).and_then(|x| x.find('>')) {
                            let ts = e + gt + 1;
                            if let Some(tail) = u.get(ts..) {
                                let te = tail.find("</a>").unwrap_or(tail.len());
                                title = strip_html(&tail[..te]);
                            }
                        }
                    }
                }
            }
        }
        if let Some(p) = seg.find("<p") {
            if let Some(tail) = seg.get(p..) {
                if let Some(gt) = tail.find('>') {
                    if let Some(x) = tail.get(gt + 1..) {
                        let pe = x.find("</p>").unwrap_or(x.len());
                        snip = strip_html(&x[..pe]);
                    }
                }
            }
        }
        if !link.is_empty() && !title.is_empty() {
            out.push(json!({"title": title.chars().take(80).collect::<String>(),
                "url": link, "snippet": snip.chars().take(240).collect::<String>()}));
        }
        rest = match rest.get(i + 14..) { Some(x) => x, None => break };
    }
    out
}

async fn ai_emit_p(app: &Arc<App>, id: &str, tx: &tokio::sync::mpsc::Sender<Result<bytes::Bytes, std::io::Error>>, v: Value) {
    {
        let mut m = app.tune.lock().await;
        let mut base = m.get(id).cloned().unwrap_or(json!({"phase":"running","log":[]}));
        if let Some(arr) = base["ai_log"].as_array_mut() {
            arr.push(v.clone());
            let n = arr.len();
            if n > 400 { arr.drain(0..n-400); }
        } else {
            base["ai_log"] = json!([v]);
        }
        let kind = v["type"].as_str().unwrap_or("");
        base["ai_phase"] = json!(match kind { "result" => "done", "error" => "failed", _ => "running" });
        // AI 阶段结束后把 phase 标成 ai_done：否则 api_deep_tune 会误判“正在运行”而直接返回 already
        if kind == "result" || kind == "error" { base["phase"] = json!("ai_done"); }
        m.insert(id.to_string(), base);
    }
    ai_emit(tx, v).await;
}

async fn ai_emit(tx: &tokio::sync::mpsc::Sender<Result<bytes::Bytes, std::io::Error>>, v: Value) {
    let _ = tx.send(Ok(bytes::Bytes::from(format!("{}\n", v)))).await;
}

/// 在 AI 输出里抠出 JSON（允许被 ``` 包住）
fn extract_json_obj(s: &str) -> Option<Value> {
    for (i, _) in s.match_indices('{') {
        let mut de = serde_json::Deserializer::from_str(&s[i..]).into_iter::<Value>();
        if let Some(Ok(v)) = de.next() {
            if v.get("candidates").is_some() { return Some(v); }
        }
    }
    let a = s.find('{')?; let b = s.rfind('}')?;
    serde_json::from_str::<Value>(&s[a..=b]).ok()
}

async fn run_ai_tune(app: Arc<App>, id: String, body: Value,
    tx: tokio::sync::mpsc::Sender<Result<bytes::Bytes, std::io::Error>>) {
    let target = body["target"].as_str().unwrap_or("").to_string();
    let cloud = body["cloud"].as_str().unwrap_or("").to_string();
    let effort = body["effort"].as_str().unwrap_or("high").to_string();
    let web = body["web"].as_bool().unwrap_or(true);

    ai_emit_p(&app, &id, &tx, json!({"type":"step","msg":"读取引擎运行规则与实例参数…"})).await;
    let inst = {
        let list = app.instances.lock().await;
        match list.iter().find(|x| x.id == id).cloned() {
            Some(x) => x, None => { ai_emit_p(&app, &id, &tx, json!({"type":"error","msg":"没有这个实例"})).await; return; }
        }
    };
    let facts = system::report();
    let prof = tuner::profile(&inst.model_file);
    let hw = tuner::hardware();
    let rec = tuner::recommend(&prof, &hw, &inst.engine, &json!({"ctx": inst.ctx, "priority":"balance"}));
    let plan = tuner::plan(&prof, &hw, rec["engine"].as_str().unwrap_or(&inst.engine));
    let en = tuner::engram_info(&inst.model_file, &inst.engine);

    let ctx_json = json!({
        "instance": {"id": inst.id, "engine": inst.engine, "ctx": inst.ctx, "kv": inst.kv,
            "ncmoe": inst.ncmoe, "batch": inst.batch, "ubatch": inst.ubatch, "threads": inst.threads,
            "gpu": inst.gpu, "gpu_mode": inst.gpu_mode, "vision": inst.vision,
            "memory_table": inst.memory_table, "model_file": inst.model_file},
        "model": {"size_gb": prof.size_gb, "quant": prof.quant, "moe": prof.moe,
            "active_b": prof.active_b, "mtp": prof.has_mtp, "basalt": prof.basalt},
        "hardware": {"gpu": hw.gpu_name, "vram_gb": hw.vram_gb, "free_vram_gb": hw.free_vram_gb,
            "ram_gb": hw.ram_gb, "cores": hw.cores},
        "engram": {"present": en["present"], "kind": en["kind"], "bytes": en["bytes"]},
        "rule_candidates": plan["candidates"],
        "rule_engine": rec
    });

    // 网络检索：Bing，取两组关键词
    let mut evidence = String::new();
    if web {
        let short = std::path::Path::new(&inst.model_file).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        let qs = vec![
            format!("basalt {} 调优 参数", short),
            format!("{} {} 显存 kv ubatch 调优", inst.engine, short),
        ];
        for q in qs {
            ai_emit_p(&app, &id, &tx, json!({"type":"search","msg":format!("网络检索：{}", q)})).await;
            let hits = web_search_bing(&q, 3).await;
            if hits.is_empty() {
                ai_emit_p(&app, &id, &tx, json!({"type":"tool","msg":"  没有拿到结果（可能被搜索源限流）"})).await;
                continue;
            }
            for h in &hits {
                ai_emit_p(&app, &id, &tx, json!({"type":"tool","msg":format!("  · {}", h["title"].as_str().unwrap_or(""))})).await;
            }
            evidence.push_str(&format!("\n### 搜索：{}\n", q));
            for h in hits {
                evidence.push_str(&format!("- {} ({})\n  {}\n", h["title"].as_str().unwrap_or(""),
                    h["url"].as_str().unwrap_or(""), h["snippet"].as_str().unwrap_or("")));
            }
        }
        if evidence.chars().count() > 6000 { evidence = evidence.chars().take(6000).collect(); }
    }

    let (url, model, key) = match resolve_ai_model(&app, &target, &cloud).await {
        Ok(v) => v,
        Err(e) => { ai_emit_p(&app, &id, &tx, json!({"type":"error","msg":e})).await; return; }
    };
    ai_emit_p(&app, &id, &tx, json!({"type":"step","msg":format!("AI 模型：{}（思考强度 {}）", model, effort)})).await;

    let system = format!("{}\n\n【引擎运行规则】\n{}\n\n【当前实例与硬件】\n{}",
        advisor::GUIDE, ai_engine_rules(), serde_json::to_string_pretty(&ctx_json).unwrap_or_default());
    let user = format!(
        "请做深度调优前的盲点分析。规则引擎已给出的候选在上面的 rule_candidates 里。\n{}\
         \n要求：\n1) 指出规则候选没覆盖的盲点（显存/上下文/带宽/引擎特性/模型架构）；\n\
         2) 给出最多 6 条可实测的额外候选，field 只能是 ubatch、batch、threads、kv、ncmoe、resident 之一（ctx 是用户给定的硬约束，不要改），value 必须是具体值；\n\
         3) 如果网络检索有相关内容就引用，没有就明说；\n\
         4) 最终只输出一个 JSON 对象，不要解释文字，格式：\n\
         {{\"summary\":\"一句话结论\",\"blind_spots\":[{{\"issue\":\"...\",\"why\":\"...\"}}],\n\
         \"candidates\":[{{\"field\":\"ubatch\",\"value\":\"64\",\"why\":\"...\"}}],\"risks\":[\"...\"]}}",
        if evidence.is_empty() { "\n（本次没有网络检索结果）\n".to_string() } else { format!("\n【网络检索结果】\n{}\n", evidence) });

    let payload = {
        let mut p = json!({"model": model, "stream": true, "max_tokens": 4096, "temperature": 0.2,
            "messages": [{"role":"system","content":system},{"role":"user","content":user}]});
        if effort != "off" {
            p["reasoning_effort"] = json!(effort);
            p["chat_template_kwargs"] = json!({"enable_thinking": true});
        } else {
            p["chat_template_kwargs"] = json!({"enable_thinking": false});
        }
        p
    };
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(900)).build().unwrap();
    let mut payload = payload;
    let mut compat_retry = false;
    let resp = loop {
        let mut req = cli.post(&url).json(&payload);
        if !key.is_empty() { req = req.header("Authorization", format!("Bearer {key}")); }
        let r = match req.send().await {
            Ok(r) => r,
            Err(e) => { ai_emit_p(&app, &id, &tx, json!({"type":"error","msg":format!("模型连接失败：{e}")})).await; return; }
        };
        if r.status().is_success() { break r; }
        let code = r.status(); let text = r.text().await.unwrap_or_default();
        // 本地小模型/旧模板可能不认 reasoning_effort 或 chat_template_kwargs：去掉后重试一次
        let compat = text.contains("reasoning effort") || text.contains("reasoning_effort")
            || text.to_lowercase().contains("jinja") || text.contains("template");
        if !compat_retry && compat {
            compat_retry = true;
            if let Some(o) = payload.as_object_mut() {
                o.remove("reasoning_effort");
                o.remove("chat_template_kwargs");
            }
            ai_emit_p(&app, &id, &tx, json!({"type":"step","msg":"本地模型模板不支持 reasoning_effort，改用兼容模式重试…"})).await;
            continue;
        }
        ai_emit_p(&app, &id, &tx, json!({"type":"error","msg":format!("模型返回 {code}：{}", text.chars().take(300).collect::<String>())})).await;
        return;
    };
    ai_emit_p(&app, &id, &tx, json!({"type":"step","msg":"模型开始分析（思考过程略过，只显示输出）…"})).await;

    let mut full = String::new();
    let mut buf = String::new();
    let mut reasoning_seen = false;
    let mut up = resp.bytes_stream();
    while let Some(chunk) = up.next().await {
        let Ok(b) = chunk else { break };
        buf.push_str(&String::from_utf8_lossy(&b));
        while let Some(pos) = buf.find('\n') {
            let line = buf[..pos].trim().to_string();
            buf = buf[pos + 1..].to_string();
            let Some(d) = line.strip_prefix("data:") else { continue };
            let d = d.trim();
            if d.is_empty() || d == "[DONE]" { continue; }
            let Ok(j) = serde_json::from_str::<Value>(d) else { continue };
            let delta = &j["choices"][0]["delta"];
            if !reasoning_seen {
                if let Some(_r) = delta["reasoning_content"].as_str() {
                    reasoning_seen = true;
                    ai_emit_p(&app, &id, &tx, json!({"type":"thinking","msg":"模型思考中…"})).await;
                }
            }
            if let Some(c) = delta["content"].as_str() {
                if !c.is_empty() {
                    full.push_str(c);
                    ai_emit_p(&app, &id, &tx, json!({"type":"delta","text": c})).await;
                }
            }
        }
    }
    let parsed = extract_json_obj(&full);
    match parsed {
        Some(v) => {
            let cands: Vec<Value> = v["candidates"].as_array().cloned().unwrap_or_default();
            ai_emit_p(&app, &id, &tx, json!({"type":"result","summary": v["summary"], "blind_spots": v["blind_spots"],
                "candidates": cands, "risks": v["risks"], "raw": full.chars().take(4000).collect::<String>()})).await;
        }
        None => {
            ai_emit_p(&app, &id, &tx, json!({"type":"result","summary":"模型没有按 JSON 输出，已保留原文","candidates":[],
                "blind_spots":[],"risks":[],"raw": full.chars().take(6000).collect::<String>()})).await;
        }
    }
}

async fn resolve_ai_model(app: &Arc<App>, target: &str, cloud: &str) -> Result<(String, String, String), String> {
    if !cloud.is_empty() {
        let list = load_cloud();
        let Some(c) = list.into_iter().find(|c| c.id == cloud) else { return Err("没有这个云端 provider".into()) };
        return Ok((format!("{}/chat/completions", c.base_url.trim_end_matches('/')), c.model, c.api_key));
    }
    let list = app.instances.lock().await.clone();
    let Some(mut inst) = list.into_iter().find(|x| x.id == target) else { return Err("没有这个本地实例".into()) };
    if inst.url.is_empty() {
        let r = api_start(State(app.clone()), AxPath(inst.id.clone())).await;
        let url = r.0["url"].as_str().unwrap_or("").to_string();
        if url.is_empty() { return Err(r.0["say"].as_str().unwrap_or("实例没有地址，且自动拉起失败").to_string()); }
        inst.url = url;
    }
    let m = served_model(&inst.url).await.unwrap_or_else(|| inst.id.clone());
    Ok((format!("{}/v1/chat/completions", inst.url.trim_end_matches('/')), m, String::new()))
}

async fn api_ai_tune(State(app): State<Arc<App>>, AxPath(id): AxPath<String>, Json(body): Json<Value>) -> Response {
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(64);
    tokio::spawn(async move { run_ai_tune(app, id, body, tx).await; });
    let body_stream = Body::from_stream(ReceiverStream::new(rx));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/x-ndjson; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .body(body_stream).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

// ---------------------------------------------------------------- 一键优化 / 一键部署
async fn bench_instance(url: &str) -> Value {
    if url.is_empty() { return json!({"ok": false, "say": "实例没有地址"}); }
    let model = served_model(url).await.unwrap_or_default();
    let filler = "本地推理引擎通过分层缓存与专家路由来平衡显存与内存。".repeat(40);
    let prompt = format!("{filler}\n\n请用一句话总结上面在讲什么。");
    let body = json!({"model": model, "stream": true, "max_tokens": 32,
        "messages": [{"role": "user", "content": prompt}]});
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(300)).build().unwrap();
    let t0 = std::time::Instant::now();
    let resp = match cli.post(format!("{}/v1/chat/completions", url.trim_end_matches('/'))).json(&body).send().await {
        Ok(r) => r,
        Err(e) => return json!({"ok": false, "say": e.to_string()}),
    };
    let mut first = None;
    let mut text = String::new();
    let mut prefill_tps: Option<f64> = None;
    let mut decode_tps: Option<f64> = None;
    let mut up = resp.bytes_stream();
    while let Some(chunk) = up.next().await {
        let Ok(b) = chunk else { break };
        let s = String::from_utf8_lossy(&b).to_string();
        for line in s.lines() {
            let Some(d) = line.strip_prefix("data:") else { continue };
            let d = d.trim();
            if d.is_empty() || d == "[DONE]" { continue; }
            if let Ok(j) = serde_json::from_str::<Value>(d) {
                if let Some(t) = j.get("timings") {
                    if let Some(v) = t["prompt_per_second"].as_f64() { prefill_tps = Some(v); }
                    if let Some(v) = t["predicted_per_second"].as_f64() { decode_tps = Some(v); }
                }
                let d0 = &j["choices"][0]["delta"];
                if let Some(c) = d0["content"].as_str().or_else(|| d0["reasoning_content"].as_str()) {
                    if first.is_none() { first = Some(t0.elapsed().as_secs_f64()); }
                    text.push_str(c);
                }
            }
        }
    }
    let total = t0.elapsed().as_secs_f64();
    let n = text.chars().count().max(1) as f64;
    let ttft = first.unwrap_or(total);
    json!({"ok": true, "ttft_s": ttft, "total_s": total,
           "chars": text.chars().count(), "chars_per_s": n / (total - ttft).max(0.05),
           "prefill_tps": prefill_tps, "decode_tps": decode_tps,
           "sample": text.chars().take(60).collect::<String>()})
}

/// 一键优化：规则算出该改什么；带 apply=1 时先测当前速度，再写回配置（可选重启）。
async fn api_autotune(State(app): State<Arc<App>>, AxPath(id): AxPath<String>, Json(body): Json<Value>) -> Json<Value> {
    let apply = body["apply"].as_bool().unwrap_or(false);
    let restart = body["restart"].as_bool().unwrap_or(false);
    let list = app.instances.lock().await.clone();
    let Some(inst) = list.iter().find(|x| x.id == id).cloned() else {
        return Json(json!({"ok": false, "say": "没有这个实例"}));
    };
    let rep = system::report_cached(false);
    let facts = rep["data"].clone();
    let vram = facts["gpu"][0]["vram_mib"].as_u64().unwrap_or(0);
    let ram_total = facts["ram"]["total_gib"].as_u64().unwrap_or(0);
    let suggestions = advisor::suggest(vram, ram_total, &inst.engine, inst.ctx, &inst.kv, inst.ncmoe);

    let mut plan = vec![];
    for s in &suggestions {
        let cur = match s.key.as_str() {
            "ctx" => inst.ctx.to_string(),
            "kv" => inst.kv.clone(),
            "ncmoe" => inst.ncmoe.to_string(),
            "ubatch" => inst.ubatch.to_string(),
            "ram_keep" => inst.ram_keep_gib.to_string(),
            "thinking" => inst.thinking.to_string(),
            _ => String::new(),
        };
        if cur != s.value { plan.push(json!({"key": s.key, "from": cur, "to": s.value, "why": s.reason})); }
    }

    let before = bench_instance(&inst.url).await;
    if !apply {
        return Json(json!({"ok": true, "plan": plan, "measured": before,
            "say": if plan.is_empty() { "当前配置已在推荐区间".to_string() }
                   else { format!("有 {} 项可优化，点「应用」写入并可选重启", plan.len()) }}));
    }
    // 应用
    let mut newi = inst.clone();
    for p in &plan {
        let v = p["to"].as_str().unwrap_or("");
        match p["key"].as_str() {
            Some("ctx") => newi.ctx = v.parse().unwrap_or(newi.ctx),
            Some("kv") => newi.kv = v.to_string(),
            Some("ncmoe") => newi.ncmoe = v.parse().unwrap_or(newi.ncmoe),
            Some("ubatch") => newi.ubatch = v.parse().unwrap_or(newi.ubatch),
            Some("ram_keep") => newi.ram_keep_gib = v.parse().unwrap_or(newi.ram_keep_gib),
            Some("thinking") => newi.thinking = v == "true" || v == "medium",
            _ => {}
        }
    }
    {
        let mut list = app.instances.lock().await;
        if let Some(pos) = list.iter().position(|x| x.id == id) { list[pos] = newi.clone(); }
        let _ = save_instances(&list);
    }
    let ub_plan = plan.iter().find(|p| p["key"] == "ubatch").cloned();
    let ub_old = inst.ubatch;
    if restart {
        let _ = api_stop(State(app.clone()), AxPath(id.clone())).await;
        let _ = api_start(State(app.clone()), AxPath(id.clone())).await;
    }
    let mut after = if restart { bench_instance(&inst.url).await } else { json!({"ok": false, "say": "未重启，速度对比跳过"}) };
    let mut verdict = String::new();

    // ubatch 这类参数在不同量化/模型上最优值差异很大：实测对比，变慢就自动回退
    if restart && ub_plan.is_some() {
        let b = before["prefill_tps"].as_f64().unwrap_or(0.0);
        let a = after["prefill_tps"].as_f64().unwrap_or(0.0);
        if b > 0.0 && a > 0.0 {
            if a + 1.0 < b * 0.95 {
                verdict = format!(" · ubatch 实测变慢（预填 {b:.0}→{a:.0} tok/s），已回退");
                newi.ubatch = ub_old;
                {
                    let mut list = app.instances.lock().await;
                    if let Some(pos) = list.iter().position(|x| x.id == id) { list[pos] = newi.clone(); }
                    let _ = save_instances(&list);
                }
                let _ = api_stop(State(app.clone()), AxPath(id.clone())).await;
                let _ = api_start(State(app.clone()), AxPath(id.clone())).await;
                after = bench_instance(&inst.url).await;
            } else {
                verdict = format!(" · ubatch 实测更快（预填 {b:.0}→{a:.0} tok/s）");
            }
        }
    }
    Json(json!({"ok": true, "applied": plan, "before": before, "after": after, "verdict": verdict,
        "say": format!("已写入 {} 项{}{}", plan.len(), if restart { "，并已重启实测" } else { "，重启后生效" }, verdict)}))
}

/// 一键部署：给一个模型文件，自动挑引擎与参数、登记实例、拉起、等就绪。

/// 短提示、长输出：只测解码速度（tok/s）
async fn bench_decode(url: &str, n: u64) -> Value {
    if url.is_empty() { return json!({"ok": false, "say": "没有地址"}); }
    let model = served_model(url).await.unwrap_or_default();
    let body = json!({"model": model, "stream": true, "max_tokens": n, "temperature": 0.7,
        "messages": [{"role":"user","content":"用中文写一段关于本地大模型推理的说明，尽量写满。"}]});
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(600)).build().unwrap();
    let t0 = std::time::Instant::now();
    let resp = match cli.post(format!("{}/v1/chat/completions", url.trim_end_matches('/'))).json(&body).send().await {
        Ok(r) => r, Err(e) => return json!({"ok": false, "say": e.to_string()}),
    };
    if !resp.status().is_success() {
        let st = resp.status(); let t = resp.text().await.unwrap_or_default();
        return json!({"ok": false, "say": format!("HTTP {}：{}", st, t.chars().take(160).collect::<String>())});
    }
    let mut first=None; let mut chars=0usize; let mut dec: Option<f64> = None; let mut pre: Option<f64> = None;
    let mut up = resp.bytes_stream();
    while let Some(chunk) = up.next().await {
        let Ok(b) = chunk else { break };
        let s = String::from_utf8_lossy(&b).to_string();
        for line in s.lines() {
            let Some(d) = line.strip_prefix("data:") else { continue };
            let d = d.trim(); if d.is_empty() || d=="[DONE]" { continue; }
            if let Ok(j) = serde_json::from_str::<Value>(d) {
                if let Some(t)=j.get("timings") {
                    if let Some(v)=t["predicted_per_second"].as_f64(){ dec=Some(v); }
                    if let Some(v)=t["prompt_per_second"].as_f64(){ pre=Some(v); }
                }
                let d0=&j["choices"][0]["delta"];
                if let Some(c)=d0["content"].as_str().or_else(|| d0["reasoning_content"].as_str()) {
                    if first.is_none(){ first=Some(t0.elapsed().as_secs_f64()); }
                    chars += c.chars().count();
                }
            }
        }
    }
    let total=t0.elapsed().as_secs_f64();
    let tps = dec.unwrap_or_else(|| chars as f64 / total.max(0.001));
    json!({"ok": true, "decode_tps": (tps*10.0).round()/10.0,
        "prefill_tps": pre.map(|v|(v*10.0).round()/10.0),
        "ttft": first.map(|v|(v*100.0).round()/100.0),
        "tokens": chars, "seconds": (total*10.0).round()/10.0})
}

async fn bench_best(url: &str, n: u64, times: usize) -> Value {
    let mut best = json!({"ok": false});
    for _ in 0..times {
        let b = bench_decode(url, n).await;
        if b["decode_tps"].as_f64().unwrap_or(0.0) > best["decode_tps"].as_f64().unwrap_or(0.0) { best = b; }
    }
    best
}

async fn wait_health(url: &str, secs: u64) -> bool {
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(3)).build().unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(secs);
    let hostport = url.trim_start_matches("http://").trim_end_matches('/').to_string();
    let mut refused = 0;
    while std::time::Instant::now() < deadline {
        // 端口一直连不上且超过 25 秒，判定启动失败，别傻等满 180 秒
        let reachable = std::net::TcpStream::connect(&hostport).is_ok();
        if !reachable {
            refused += 1;
            if refused > 12 { return false; }
        } else { refused = 0; }
        if let Ok(r) = cli.get(format!("{}/health", url.trim_end_matches('/'))).send().await {
            if r.status().is_success() {
                let t = r.text().await.unwrap_or_default();
                if t.contains("\"ok\"") || t.contains("\"status\":\"ok\"") { return true; }
            }
        }
        tokio::time::sleep(Duration::from_millis(800)).await;
    }
    false
}

fn apply_patch(i: &mut Instance, field: &str, val: &str) {
    match field {
        "kv" => i.kv = val.to_string(),
        "ubatch" => i.ubatch = val.parse().unwrap_or(i.ubatch),
        "batch" => i.batch = val.parse().unwrap_or(i.batch),
        "threads" => i.threads = val.parse().unwrap_or(i.threads),
        "ncmoe" => i.ncmoe = val.parse().unwrap_or(i.ncmoe),
        "resident" => i.resident_gib = val.parse().unwrap_or(i.resident_gib),
        "ctx" => i.ctx = val.parse().unwrap_or(i.ctx),
        "spec" => {
            // 清掉历史遗留的 flag 与所有裸数字，避免出现 "-t 8 1 2 3 --spec-draft-n-max 4"
            i.extra.retain(|x| x != "--spec-draft-n-max" && !x.chars().all(|c| c.is_ascii_digit()));
            i.extra.push("--spec-draft-n-max".into());
            i.extra.push(val.into());
        }
        _ => {}
    }
}

/// 深度调优：分阶段坐标搜索 + 云端顾问补充候选


/// 最近一次深度调优的实测结果（从 tuning/*.json 读，后端重启也不丢）
fn last_tune_summary(id: &str) -> Option<Value> {
    let dir = paths::home().join("tuning");
    let mut newest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if !n.starts_with(&format!("{id}-deep-")) || !n.ends_with(".json") { continue; }
        if let Ok(md) = e.metadata() {
            if let Ok(t) = md.modified() {
                if newest.as_ref().map(|(nt, _)| t > *nt).unwrap_or(true) { newest = Some((t, e.path())); }
            }
        }
    }
    let (t, p) = newest?;
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
    let b = v["baseline"]["decode_tps"].as_f64().unwrap_or(0.0);
    let f = v["final"]["decode_tps"].as_f64().unwrap_or(0.0);
    if f <= 0.0 { return None; }
    let at = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(json!({"baseline": b, "final": f,
        "gain": if b > 0.0 { (f - b) / b * 100.0 } else { 0.0 },
        "baseline_failed": b <= 0.0, "at": at}))
}

async fn api_tune_plan(State(app): State<Arc<App>>, AxPath(id): AxPath<String>, Json(prefs): Json<Value>) -> Json<Value> {
    let Some(inst) = app.instances.lock().await.iter().find(|x| x.id==id).cloned() else {
        return Json(json!({"ok":false,"say":"没有这个实例"}));
    };
    let prof = tuner::profile(&inst.model_file);
    let hw = tuner::hardware();
    let rec = tuner::recommend(&prof, &hw, &inst.engine, &prefs);
    let cand = tuner::plan(&prof, &hw, &rec["engine"].as_str().unwrap_or("llamacpp"));
    let engram = tuner::engram_info(&inst.model_file, &inst.engine);
    let nvfp4 = json!({
        "capable": hw.cc >= 12.0,
        "already": tuner::is_nvfp4(&inst.model_file),
        "gpu": hw.gpu_name,
        "bytes": std::fs::metadata(&inst.model_file).map(|m| m.len()).unwrap_or(0)
    });
    Json(json!({"ok":true,"recommend":rec,"plan":cand,"instance":inst,"engram":engram,
        "last_tune": last_tune_summary(&id), "nvfp4": nvfp4}))
}

async fn api_tune_strategy(State(app): State<Arc<App>>, AxPath(id): AxPath<String>) -> Json<Value> {
    let Some(inst) = app.instances.lock().await.iter().find(|x| x.id==id).cloned() else {
        return Json(json!({"ok":false,"say":"没有这个实例"}));
    };
    let prof = tuner::profile(&inst.model_file);
    let hw = tuner::hardware();
    let plan = tuner::plan(&prof, &hw, &inst.engine);
    Json(json!({"ok": true, "plan": plan, "instance": inst}))
}

/// 依赖安装：需要用户确认后才会执行
async fn api_tune_deps_install(Json(body): Json<Value>) -> Json<Value> {
    let name = body["name"].as_str().unwrap_or("");
    let url = body["url"].as_str().unwrap_or("");
    if name.is_empty() { return Json(json!({"ok":false,"say":"缺依赖名"})); }
    if url.is_empty() { return Json(json!({"ok":false,"say":format!("{name} 暂无可用的自动下载地址，请手动安装")})); }
    let id = assets::start(assets::new_jobs(), "deps".into(), name.into(), url.into()).await;
    Json(json!({"ok":true,"id":id,"say":format!("已开始下载 {name}")}))
}

fn tuning_settings() -> Value {
    std::fs::read_to_string(paths::config("tuning.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or_else(|| json!({"upload_reports": false, "endpoint": ""}))
}

async fn api_tuning_settings() -> Json<Value> { Json(json!({"ok": true, "cfg": tuning_settings()})) }

async fn api_tuning_settings_set(Json(body): Json<Value>) -> Json<Value> {
    let mut c = tuning_settings();
    if let Some(v) = body["upload_reports"].as_bool() { c["upload_reports"] = json!(v); }
    if let Some(v) = body["endpoint"].as_str() { c["endpoint"] = json!(v); }
    let p = paths::config("tuning.json");
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    match std::fs::write(&p, c.to_string()) {
        Ok(_) => Json(json!({"ok": true, "cfg": c})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

async fn api_tune_status(State(app): State<Arc<App>>, AxPath(id): AxPath<String>) -> Json<Value> {
    let m = app.tune.lock().await;
    Json(m.get(&id).cloned().unwrap_or(json!({"phase":"idle"})))
}

/// 深度调优：后台执行，前端轮询进度
async fn api_deep_tune(State(app): State<Arc<App>>, AxPath(id): AxPath<String>, body: Json<Value>) -> Json<Value> {
    let gpu = body["gpu"].as_str().unwrap_or("").to_string();
    let mut mem = body["mem"].as_bool().unwrap_or(false);
    let ai_candidates = body["ai_candidates"].as_array().cloned().unwrap_or_default();
    let ctx_pref = body["ctx"].as_u64().unwrap_or(0);
    let Some(mut inst0) = app.instances.lock().await.iter().find(|x| x.id == id).cloned() else {
        return Json(json!({"ok":false,"say":"没有这个实例"}));
    };
    if ctx_pref > 0 && inst0.ctx != ctx_pref {
        inst0.ctx = ctx_pref;
        let mut list = app.instances.lock().await;
        if let Some(p) = list.iter().position(|x| x.id == id) { list[p].ctx = ctx_pref; }
        let _ = save_instances(&list);
    }
    if inst0.memory_table == "off" { mem = false; }
    if inst0.memory_table == "on" { mem = true; }
    if !gpu.is_empty() && gpu != inst0.gpu {
        inst0.gpu = gpu;
        let mut list = app.instances.lock().await;
        if let Some(p) = list.iter().position(|x| x.id == id) { list[p].gpu = inst0.gpu.clone(); }
        let _ = save_instances(&list);
    }
    if inst0.url.is_empty() {
        let r = api_start(State(app.clone()), AxPath(id.clone())).await;
        let url = r.0["url"].as_str().unwrap_or("").to_string();
        if url.is_empty() { return Json(json!({"ok":false,"say": r.0["say"].as_str().unwrap_or("实例没有地址，自动拉起失败")})); }
        inst0.url = url;
    }
    {
        let mut m = app.tune.lock().await;
        let cur = m.get(&id).cloned().unwrap_or(json!({}));
        if cur["phase"] == json!("running") { return Json(json!({"ok":true,"already":true})); }
        let ai_log = cur.get("ai_log").cloned().unwrap_or(json!([]));
        m.insert(id.clone(), json!({"phase":"running","done":0,"total":0,"current":"基线测速","started":unix_secs(),"log":[],"ai_log":ai_log,"ai_phase":"done"}));
    }
    let app2 = app.clone();
    let iid = id.clone();
    tokio::spawn(async move { run_deep_tune(app2, iid, inst0, mem, ai_candidates).await; });
    Json(json!({"ok":true,"started":true}))
}

async fn stop_other_instances(app: &Arc<App>, keep: &str) {
    let list = app.instances.lock().await.clone();
    for i in list {
        if i.id != keep && !i.url.is_empty() {
            let _ = api_stop(State(app.clone()), AxPath(i.id.clone())).await;
        }
    }
}

async fn run_deep_tune(app: Arc<App>, id: String, inst0: Instance, mem: bool, ai_candidates: Vec<Value>) {
    let mut url = inst0.url.clone();
    let dir = paths::home().join("tuning"); let _ = std::fs::create_dir_all(&dir);
    let stamp = chrono_now();

    let set = |app: &Arc<App>, v: Value| { let app = app.clone(); async move {
        let mut m = app.tune.lock().await; m.insert(id_clone(&v), v); } };
    // 简化：直接写字段辅助
    macro_rules! upd {
        ($v:expr) => {{
            let mut m = app.tune.lock().await;
            let mut base = m.get(&id).cloned().unwrap_or(json!({}));
            if let (Some(b), Some(p)) = (base.as_object_mut(), $v.as_object()) {
                for (k, val) in p { b.insert(k.clone(), val.clone()); }
            }
            m.insert(id.clone(), base);
        }};
    }
    macro_rules! log {
        ($t:expr) => {{
            let mut m = app.tune.lock().await;
            let mut base = m.get(&id).cloned().unwrap_or(json!({"log":[]}));
            if let Some(arr) = base["log"].as_array_mut() { arr.push(json!({"t": unix_secs(), "msg": $t})); }
            m.insert(id.clone(), base);
        }};
    }

    if mem { setup_memory_table(&app, &id, &inst0).await; }
    // 低显存设备：先停掉其他实例，给调优模型腾出显存/内存
    stop_other_instances(&app, &id).await;
    log!("已停止其他运行中的实例，为调优释放显存/内存".to_string());

    // 目标实例可能已停止（url 仍在，但进程没了）：先真正拉起，否则基线必然失败
    let hostport = url.trim_start_matches("http://").trim_end_matches('/').to_string();
    if std::net::TcpStream::connect(&hostport).is_err() {
        log!("目标实例未运行，正在启动实例…".to_string());
        let r = api_start(State(app.clone()), AxPath(id.clone())).await;
        let say = r.0["say"].as_str().unwrap_or("启动失败").to_string();
        if r.0["ok"].as_bool() == Some(false) {
            log!(format!("实例启动失败：{}", say));
            diag::record("tune", &format!("{} 实例启动失败：{}", id, say));
            upd!(json!({"phase":"done", "stage":-1, "stage_label":"实例启动失败", "done":0, "total":0,
                "error": format!("实例启动失败：{}", say), "finished": unix_secs(),
                "baseline_tps":0.0, "best_tps":0.0}));
            return;
        }
        if let Some(u) = r.0["url"].as_str().filter(|x| !x.is_empty()) { url = u.to_string(); }
        tokio::time::sleep(Duration::from_millis(800)).await;
    }
    if !wait_health(&url, 180).await {
        let say = "实例 3 分钟内没有就绪，调优未开始".to_string();
        log!(say.clone());
        diag::record("tune", &format!("{} {}", id, say));
        upd!(json!({"phase":"done", "stage":-1, "stage_label":"实例启动失败", "done":0, "total":0,
            "error": say, "finished": unix_secs(), "baseline_tps":0.0, "best_tps":0.0}));
        return;
    }
    let base_bench = bench_decode(&url, 160).await;
    let base_tps = base_bench["decode_tps"].as_f64().unwrap_or(0.0);
    if base_bench["ok"].as_bool() != Some(true) || base_tps <= 0.0 {
        let say = base_bench["say"].as_str().unwrap_or("实例没有返回内容").to_string();
        log!(format!("基线测速失败：{}", say));
        diag::record("tune", &format!("{} 基线测速失败：{}", id, say));
        upd!(json!({"phase":"done", "stage":-1, "stage_label":"基线失败", "done":0, "total":0,
            "error": format!("基线测速失败：{}", say), "finished": unix_secs(),
            "baseline_tps": base_tps, "best_tps": base_tps}));
        return;
    }
    let _ = std::fs::write(dir.join(format!("{id}-baseline-{stamp}.json")),
        serde_json::to_string_pretty(&json!({"instance": inst0, "bench": base_bench})).unwrap_or_default());
    log!(format!("基线 {} tok/s", (base_tps*10.0).round()/10.0));

    // 精简候选：ubatch 2 个 + threads 1 + kv 1（有 MoE 再加 ncmoe 1）
    let prof = tuner::profile(&inst0.model_file);
    let hw = tuner::hardware();
    let tplan = tuner::plan(&prof, &hw, &inst0.engine);
    let mut by_field: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for c in tplan["candidates"].as_array().cloned().unwrap_or_default() {
        let f = c["field"].as_str().unwrap_or("").to_string();
        let v = c["value"].as_str().unwrap_or("").to_string();
        if f.is_empty() || v.is_empty() || f == "spec" { continue; }
        by_field.entry(f).or_default().push(v);
    }
    let mut stages: Vec<(String, Vec<String>)> = vec![];
    for (f, cap) in [("ubatch",2),("batch",2),("resident",3),("kv",2),("ncmoe",2),("threads",2)] {
        if let Some(vals) = by_field.get(f) { let take: Vec<String> = vals.iter().take(cap).cloned().collect(); if !take.is_empty() { stages.push((f.to_string(), take)); } }
    }
    // AI 补充候选：只收可实测字段，和规则候选去重
    let allowed = ["ubatch", "batch", "threads", "kv", "ncmoe", "resident"];
    let mut trials: Vec<(String, String)> = vec![];
    for (f, vals) in stages { for v in vals { trials.push((f.clone(), v)); } }
    let mut ai_added = 0usize;
    for c in &ai_candidates {
        let f = c["field"].as_str().unwrap_or("").to_string();
        let v = c["value"].as_str().map(|x| x.to_string())
            .unwrap_or_else(|| c["value"].to_string()).trim().to_string();
        if !allowed.contains(&f.as_str()) || v.is_empty() { continue; }
        if f != "kv" && !v.chars().all(|x| x.is_ascii_digit() || x == '-') { continue; }
        if f == "kv" && !["fp8", "int8", "q4_0", "q8_0", "k8v4", "fp16"].contains(&v.as_str()) { continue; }
        if trials.iter().any(|(a, b)| a == &f && b == &v) { continue; }
        trials.push((f, v)); ai_added += 1;
    }
    if hw.vram_gb > 0.0 && hw.vram_gb < 20.0 && trials.len() > 10 { trials.truncate(10); }
    let mut groups: Vec<(String, Vec<String>)> = vec![];
    for (f, v) in trials.iter() {
        if let Some(g) = groups.iter_mut().find(|(x, _)| x == f) { g.1.push(v.clone()); }
        else { groups.push((f.clone(), vec![v.clone()])); }
    }
    let total: usize = groups.len();
    let stage_names = json!([
        "思考：分析模型与候选","第 1 轮：多参数实测","第 2 轮：多参数实测","第 3 轮：多参数实测",
        "第 4 轮：多参数实测","第 5 轮：多参数实测","第 6 轮：多参数实测","第 7 轮：多参数实测",
        "确认最优参数","重启并最终实测","生成报告"
    ]);
    upd!(json!({"total": total, "done": 0, "baseline_tps": base_tps, "best_tps": base_tps,
        "ai_added": ai_added, "stage": 1, "stage_label": "思考：分析模型与候选", "stages": stage_names.clone()}));
    log!(format!("参数候选 {} 组（AI 补充 {} 个）：{}", total, ai_added,
        groups.iter().map(|(f, vs)| format!("{}({} 个值)", f, vs.len())).collect::<Vec<_>>().join(" ")));

    let mut best_tps = base_tps;
    let mut best = inst0.clone();
    let mut cur = inst0.clone();
    let mut history: Vec<Value> = vec![json!({"stage":"baseline","value":"当前配置","bench":base_bench})];
    let mut done = 0usize;
    let mut fails = 0usize;
    let mut last_err = String::new();
    for (ci, (field, vals)) in groups.iter().enumerate() {
        let base = cur.clone();
        let mut field_best: Option<(f64, Instance)> = None;
        for v in vals.iter() {
            let mut trial = base.clone();
            apply_patch(&mut trial, field, v);
            {
                let mut list = app.instances.lock().await;
                if let Some(p) = list.iter().position(|x| x.id == id) { list[p] = trial.clone(); }
                let _ = save_instances(&list);
            }
            let _ = api_stop(State(app.clone()), AxPath(id.clone())).await;
            tokio::time::sleep(Duration::from_millis(500)).await;
            let _ = api_start(State(app.clone()), AxPath(id.clone())).await;
            let ready = wait_health(&url, 150).await;
            let vi = vals.iter().position(|x| x == v).unwrap_or(0) + 1;
            upd!(json!({"stage": 2 + (ci * 7 / total.max(1)) as u64, "stage_label": format!("候选实测 {}/{}", ci + 1, total),
                "done": ci, "total": total,
                "current": format!("候选 {}/{}：{} = {}，第 {}/{} 次实测", ci + 1, total, field, v, vi, vals.len()),
                "sub": format!("{}/{}", vi, vals.len()), "best_tps": best_tps}));
            log!(format!("=== 候选 {}/{}：{} = {}，第 {}/{} 次实测 ===", ci + 1, total, field, v, vi, vals.len()));
            let mut reps: Vec<f64> = vec![];
            let mut last = if ready { String::new() } else { "启动超时".to_string() };
            let b = bench_decode(&url, 160).await;
            let tps = b["decode_tps"].as_f64().unwrap_or(0.0);
            if b["ok"].as_bool() == Some(true) && tps > 0.0 { reps.push(tps); }
            else { last = b["say"].as_str().unwrap_or("实例没有返回内容").to_string(); }
            let vmax = reps.iter().cloned().fold(0.0f64, f64::max);
            let ok = !reps.is_empty();
            let bench = json!({"ok": ok, "decode_tps": vmax, "reps": reps, "say": last});
            history.push(json!({"stage":field,"value":v,"ready":ready,"bench":bench,"candidate":ci+1}));
            log!(format!("    → 本次 {:.1} tok/s", vmax));
            if ok {
                fails = 0;
                if vmax > field_best.as_ref().map(|(t, _)| *t).unwrap_or(0.0) { field_best = Some((vmax, trial.clone())); }
            } else {
                fails += 1;
                last_err = last;
                if fails >= 3 {
                    let msg = format!("连续 {} 次候选实测失败，调优中止：{}", fails, last_err);
                    log!(msg.clone());
                    diag::record("tune", &msg);
                    upd!(json!({"phase":"done", "stage":-1, "stage_label":"调优中止", "done":ci, "total":total,
                        "error": msg, "finished": unix_secs(), "best_tps": best_tps}));
                    return;
                }
            }
        }
        if let Some((tps, inst)) = field_best {
            if tps > best_tps { best_tps = tps; best = inst.clone(); }
            cur = inst;
        }
        done = ci + 1;
        upd!(json!({"done": done, "total": total, "best_tps": best_tps,
            "current": format!("候选 {}/{}：{} 完成", done, total, field)}));
        log!(format!("=== 候选 {}/{} 完成：{} 最好 {:.1} tok/s ===", done, total, field, best_tps));
    }

    // 恢复最优配置并启动（收尾阶段：界面要能看到在做什么）
    upd!(json!({"stage": 9, "stage_label": "确认最优参数", "current": "确认最优参数…"}));
    log!("候选测完，正在应用最优配置并重启复测…".to_string());
    {
        let mut list = app.instances.lock().await;
        if let Some(p) = list.iter().position(|x| x.id == id) { list[p] = best.clone(); }
        let _ = save_instances(&list);
    }
    let _ = api_stop(State(app.clone()), AxPath(id.clone())).await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    let _ = api_start(State(app.clone()), AxPath(id.clone())).await;
    upd!(json!({"stage": 10, "stage_label": "应用最优配置", "current": "应用最优配置并拉起实例…"}));
    log!("应用最优配置，等待实例就绪（最多 3 分钟）…".to_string());
    let ready = wait_health(&url, 180).await;
    if !ready { log!("实例 3 分钟内没有就绪；配置已写入，最终值沿用候选最好成绩".to_string()); }
    // 引擎级最终实测（不经过 AI）：保存最优参数、重启后真实测一次
    let final_tps = if ready {
        log!("实例已就绪，进行最终引擎实测…".to_string());
        let b = bench_best(&url, 160, 2).await;
        if b["ok"].as_bool() == Some(true) && b["decode_tps"].as_f64().unwrap_or(0.0) > 0.0 { b }
        else { log!("最终实测失败，沿用候选最好成绩".to_string()); json!({"ok": false, "decode_tps": best_tps, "fallback": true}) }
    } else {
        json!({"ok": false, "decode_tps": best_tps, "fallback": true})
    };
    upd!(json!({"stage": 11, "stage_label": "生成报告", "current": "生成报告…"}));
    let ft = final_tps["decode_tps"].as_f64().unwrap_or(best_tps);
    let _ = std::fs::write(dir.join(format!("{id}-deep-{stamp}.json")),
        serde_json::to_string_pretty(&json!({"baseline": base_bench, "best": best, "history": history, "final": final_tps})).unwrap_or_default());

    let elapsed = {
        let m = app.tune.lock().await;
        unix_secs().saturating_sub(m.get(&id).and_then(|v| v["started"].as_u64()).unwrap_or(unix_secs()))
    };
    // 测试报告：候选/最终的解码速度分布、预填充、上下文、记忆表状态
    let mut tps_list: Vec<f64> = history.iter()
        .filter(|h| h["stage"].as_str() != Some("baseline") && h["bench"]["ok"].as_bool() == Some(true))
        .filter_map(|h| h["bench"]["decode_tps"].as_f64()).collect();
    if ft > 0.0 { tps_list.push(ft); }
    let (dmax, dmin, davg) = if tps_list.is_empty() { (0.0, 0.0, 0.0) } else {
        let mx = tps_list.iter().cloned().fold(f64::MIN, f64::max);
        let mn = tps_list.iter().cloned().fold(f64::MAX, f64::min);
        (mx, mn, tps_list.iter().sum::<f64>() / tps_list.len() as f64)
    };
    let bench_tokens: u64 = history.iter().filter_map(|h| h["bench"]["tokens"].as_u64()).sum::<u64>()
        + final_tps["tokens"].as_u64().unwrap_or(0);
    let en = tuner::engram_info(&best.model_file, &best.engine);
    let row_bytes = en["row_bytes"].as_u64().unwrap_or(0);
    let calls_est = bench_tokens.saturating_mul(16);
    let final_secs = final_tps["seconds"].as_f64().unwrap_or(0.0);
    let read_est = if row_bytes > 0 && final_secs > 0.0 {
        calls_est as f64 * row_bytes as f64 / final_secs / 1_048_576.0
    } else { 0.0 };
    let sys = system::report_cached(false);
    let sd = &sys["data"];
    let model_name = std::path::Path::new(&best.model_file).file_name()
        .map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
    let model_bytes = std::fs::metadata(&best.model_file).map(|m| m.len()).unwrap_or(0);
    let report = json!({
        "system": {
            "os": sd["os"]["pretty"], "os_kind": sd["os"]["os"], "kernel": sd["os"]["kernel"],
            "cpu": sd["cpu"]["model"], "physical_cores": sd["cpu"]["physical_cores"],
            "gpu": sd["gpu"][0]["name"], "gpu_vram_gib": (sd["gpu"][0]["vram_mib"].as_u64().unwrap_or(0) as f64 / 1024.0 * 10.0).round() / 10.0,
            "driver": sd["gpu"][0]["driver"]
        },
        "model": {
            "name": model_name, "bytes": model_bytes, "engine": best.engine,
            "gpu": best.gpu, "ctx": best.ctx, "vision": best.vision, "kv": best.kv,
            "accel": if best.engine == "basalt" { "nvfp4/cuda" } else { "cpu/cuda" }
        },
        "final_config": {
            "ctx": best.ctx, "kv": best.kv, "ubatch": best.ubatch, "batch": best.batch, "resident_gib": best.resident_gib,
            "threads": best.threads, "ncmoe": best.ncmoe, "thinking": best.thinking,
            "vision": best.vision, "memory_table": best.memory_table
        },
        "ctx": best.ctx, "kv": best.kv, "ubatch": best.ubatch, "ncmoe": best.ncmoe, "threads": best.threads,
        "decode_max": dmax, "decode_min": dmin, "decode_avg": davg, "decode_final": ft,
        "baseline_tps": base_tps, "prefill_tps": final_tps["prefill_tps"].as_f64().unwrap_or(0.0),
        "ttft_s": final_tps["ttft"].as_f64().unwrap_or(0.0),
        "trials": tps_list.len(),
        "memtable": {
            "present": en["present"], "kind": en["kind"], "bytes": en["bytes"],
            "rows": en["rows"], "row_bytes": row_bytes, "policy": best.memory_table,
            "calls_est": calls_est, "read_mib_s_est": read_est,
            "note": "basalt 的 /metrics 不暴露 PLE 计数；调用数与读取速度按 16 行/token 估算"
        }
    });
    let _ = std::fs::write(dir.join(format!("{id}-report-{stamp}.json")),
        serde_json::to_string_pretty(&report).unwrap_or_default());
    {
        let tc = tuning_settings();
        let endpoint = tc["endpoint"].as_str().unwrap_or("").to_string();
        if tc["upload_reports"].as_bool() == Some(true) && !endpoint.is_empty() {
            let cli = reqwest::Client::builder().timeout(Duration::from_secs(15)).build();
            if let Ok(cli) = cli {
                match cli.post(&endpoint).json(&report).send().await {
                    Ok(r) if r.status().is_success() => log!("匿名调优报告已上传".to_string()),
                    _ => log!("匿名调优报告上传失败，已保留本地副本".to_string()),
                }
            }
        } else {
            log!("调优报告仅保存在本机（匿名上传已关闭）".to_string());
        }
    }
    upd!(json!({
        "phase":"done", "done": total, "total": total, "current":"完成", "stage": 11, "stage_label": "完成",
        "report": report,
        "baseline_tps": base_tps, "best_tps": ft, "candidate_best_tps": best_tps,
        "baseline_ok": base_bench["ok"].as_bool().unwrap_or(false), "elapsed": elapsed,
        "final": final_tps, "final_ok": final_tps["ok"].as_bool().unwrap_or(false), "best_cfg": best, "history": history
    }));
    log!("完成");
}

fn id_clone(v: &Value) -> String { v["__id"].as_str().unwrap_or("").to_string() }

fn chrono_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    secs.to_string()
}

async fn api_quickdeploy(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let file = body["model_file"].as_str().unwrap_or("").to_string();
    if file.is_empty() || !std::path::Path::new(&file).exists() {
        return Json(json!({"ok": false, "say": "模型文件不存在"}));
    }
    let lower = file.to_lowercase();
    let engine = if lower.ends_with(".basalt") { "basalt" } else { "llamacpp" };
    let id = body["id"].as_str().map(|s| s.to_string()).unwrap_or_else(|| {
        std::path::Path::new(&file).file_stem().map(|s| s.to_string_lossy().to_lowercase().replace(['.', '_', ' '], "-"))
            .unwrap_or_else(|| "model".into())
    });
    let port = body["port"].as_u64().unwrap_or(8095) as u16;
    // 显存/内存决定初始参数
    let rep = system::report_cached(false);
    let vram = rep["data"]["gpu"][0]["vram_mib"].as_u64().unwrap_or(0);
    let free_vram = vram.saturating_sub(rep["data"]["gpu"][0]["used_mib"].as_u64().unwrap_or(0));
    let ctx = if free_vram > 12000 { 32768 } else { 16384 };
    let mut inst = Instance { id: id.clone(), name: id.clone(), engine: engine.into(), url: format!("http://127.0.0.1:{port}"),
        model_file: file.clone(), port, ctx, kv: "int8".into(), gpu: "gpu0".into(), thinking: true,
        ubatch: if engine == "llamacpp" { 31 } else { 512 }, threads: 12, ..Instance::default() };
    if engine == "llamacpp" { inst.ncmoe = 12; }
    {
        let mut list = app.instances.lock().await;
        if let Some(pos) = list.iter().position(|x| x.id == id) { list[pos] = inst.clone(); } else { list.push(inst.clone()); }
        let _ = save_instances(&list);
    }
    let started = api_start(State(app.clone()), AxPath(id.clone())).await.0;
    Json(json!({"ok": true, "instance": inst, "start": started,
        "say": "已登记并拉起，参数按当前显存自动选（16k–32k ctx / int8 KV / ncmoe 12）"}))
}

async fn api_engines_storage() -> Json<Value> { Json(install::storage_info()) }

async fn api_engines_storage_set(Json(body): Json<Value>) -> Json<Value> {
    let root = body["root"].as_str().unwrap_or("").trim().to_string();
    Json(install::set_root(&root))
}

async fn api_install(Json(body): Json<Value>) -> Json<Value> {
    let engine = body["engine"].as_str().unwrap_or("").to_string();
    let file = body["file"].as_str().unwrap_or("").to_string();
    if engine.is_empty() || file.is_empty() { return Json(json!({"ok": false, "say": "缺 engine/file"})); }
    install::queued(&engine);
    let (e2, f2) = (engine.clone(), file.clone());
    tokio::task::spawn_blocking(move || { install::install(&e2, &f2); });
    Json(json!({"ok": true, "started": true, "say": "已开始安装"}))
}

async fn api_install_status(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    Json(install::status(q.get("id").map(|s| s.as_str()).unwrap_or("")))
}


// ---------------------------------------------------------------- 会话 / 工作区
async fn api_sessions() -> Json<Value> { Json(sessions::list_view()) }
async fn api_session_create(Json(b): Json<Value>) -> Json<Value> {
    Json(sessions::create(b["title"].as_str().unwrap_or(""), b["workspace"].as_str().unwrap_or(""), b["model"].as_str().unwrap_or("")))
}
async fn api_session_get(AxPath(id): AxPath<String>) -> Json<Value> {
    match sessions::get(&id) {
        Some(mut s) => {
            s.files.retain(|p| std::path::Path::new(p).exists());
            Json(json!({"ok": true, "session": s}))
        }
        None => Json(json!({"ok": false, "say": "没有这个会话"})),
    }
}
async fn api_session_update(AxPath(id): AxPath<String>, Json(b): Json<Value>) -> Json<Value> {
    Json(sessions::update(&id, &b))
}
async fn api_session_delete(AxPath(id): AxPath<String>) -> Json<Value> { Json(sessions::delete(&id)) }

async fn api_installed(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    Json(install::list_installed(q.get("engine").map(|s| s.as_str()).unwrap_or("")))
}

fn pid_for_port(port: u16) -> Option<u32> {
    let out = std::process::Command::new("ss").args(["-ltnp"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let needle = format!(":{port} ");
    for line in text.lines() {
        if !line.contains(&needle) { continue; }
        let Some(i) = line.find("pid=") else { continue };
        let digits: String = line[i + 4..].chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(pid) = digits.parse::<u32>() { return Some(pid); }
    }
    None
}
fn proc_start_epoch(pid: u32) -> Option<f64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after = stat.rsplit(')').next()?;
    let fields: Vec<&str> = after.split_whitespace().collect();
    let ticks: u64 = fields.get(19)?.parse().ok()?; // field 22 overall = starttime
    let sys = std::fs::read_to_string("/proc/stat").ok()?;
    let btime: u64 = sys.lines().find(|l| l.starts_with("btime "))?
        .split_whitespace().nth(1)?.parse().ok()?;
    Some(btime as f64 + ticks as f64 / 100.0)
}
async fn api_instances(State(app): State<Arc<App>>) -> Json<Value> {
    let list = app.instances.lock().await.clone();
    let mut out = vec![];
    for m in list {
        let h = if m.url.is_empty() { json!({"status": "unset"}) } else { health_of(&m.url).await };
        let alive = h["status"].as_str().map(|s| s == "ok").unwrap_or(false)
            || h.get("loaded").and_then(|v| v.as_bool()).unwrap_or(false);
        let started = if alive { pid_for_port(m.port).and_then(proc_start_epoch) } else { None };
        out.push(json!({
            "started": started,
            "id": m.id, "name": m.name, "engine": m.engine, "url": m.url, "model": m.model_file,
            "port": m.port, "ctx": m.ctx, "max_tokens": m.max_tokens, "maxTokens": m.max_tokens, "gpu": m.gpu, "gpu_mode": m.gpu_mode,
            "kv": m.kv, "ncmoe": m.ncmoe, "batch": m.batch, "ubatch": m.ubatch, "threads": m.threads,
            "flash_attn": m.flash_attn, "thinking": m.thinking, "vision": m.vision,
            "resident_gib": m.resident_gib, "ram_keep_gib": m.ram_keep_gib,
            "alive": alive, "health": h,
        }));
    }
    Json(json!({"ok": true, "instances": out}))
}

async fn api_instances_save(State(app): State<Arc<App>>, Json(mut body): Json<Instance>) -> Json<Value> {
    if body.id.is_empty() { return Json(json!({"ok": false, "say": "缺少 id"})); }
    let mut list = app.instances.lock().await;
    if let Some(pos) = list.iter().position(|x| x.id == body.id) {
        list[pos] = body.clone();
    } else {
        list.push(body.clone());
    }
    let res = save_instances(&list);
    Json(json!({"ok": res.is_ok(), "instance": body}))
}

async fn api_instance_delete(State(app): State<Arc<App>>, AxPath(id): AxPath<String>,
                             Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let purge = q.get("purge").map(|v| v == "1" || v == "true").unwrap_or(false);
    let mut list = app.instances.lock().await;
    let Some(pos) = list.iter().position(|x| x.id == id) else {
        return Json(json!({"ok": false, "say": "没有这个实例"}));
    };
    let removed = list.remove(pos);
    let saved = save_instances(&list);
    drop(list);
    let mut out = json!({"ok": saved.is_ok(), "id": id, "purged": false});
    if purge && !removed.model_file.is_empty() {
        let path = std::path::PathBuf::from(&removed.model_file);
        if path.is_file() {
            match std::fs::remove_file(&path) {
                Ok(_) => { out["purged"] = json!(true); out["say"] = json!(format!("实例与模型文件都已删除：{}", path.display())); }
                Err(e) => { out["say"] = json!(format!("实例已删，但文件删不掉：{e}")); }
            }
        } else if path.is_dir() {
            match std::fs::remove_dir_all(&path) {
                Ok(_) => { out["purged"] = json!(true); out["say"] = json!(format!("实例与模型目录都已删除：{}", path.display())); }
                Err(e) => { out["say"] = json!(format!("实例已删，但目录删不掉：{e}")); }
            }
        } else {
            out["say"] = json!(format!("实例已删；模型文件不存在：{}", path.display()));
        }
    } else if !removed.model_file.is_empty() {
        out["say"] = json!(format!("实例已删，模型文件保留：{}", removed.model_file));
    }
    Json(out)
}

fn unit_for(id: &str) -> Option<String> {
    let out = std::process::Command::new("systemctl").args(["--user","list-units","--type=service","--all","--no-legend","--plain"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut best: Option<String> = None;
    for line in text.lines() {
        let name = line.split_whitespace().next().unwrap_or("");
        if !name.ends_with(".service") { continue; }
        if name.contains(id) {
            if name.starts_with("basalt-") || name.starts_with("llama") { return Some(name.to_string()); }
            best.get_or_insert(name.to_string());
        }
    }
    best
}

async fn persist_instance_url(app: &Arc<App>, id: &str, url: &str) {
    let mut list = app.instances.lock().await;
    if let Some(x) = list.iter_mut().find(|x| x.id == id) { x.url = url.to_string(); }
    let _ = save_instances(&list);
}

async fn api_start(State(app): State<Arc<App>>, AxPath(id): AxPath<String>) -> Json<Value> {
    let list = app.instances.lock().await.clone();
    let Some(m) = list.into_iter().find(|x| x.id == id) else {
        return Json(json!({"ok": false, "say": "没有这个实例"}));
    };
    if m.memory_table == "on" {
        let info = tuner::engram_info(&m.model_file, &m.engine);
        if info["present"].as_bool() != Some(true) && info["supported"].as_bool() == Some(true) {
            return Json(json!({"ok": false,
                "say": "参数要求启用记忆表，但模型包里没有；先下载/合并，或把「记忆表」改成自动"}));
        }
    }
    // 已经在线就不用重复拉
    if !m.url.is_empty() {
        let h = health_of(&m.url).await;
        if h["status"] == "ok" || h.get("loaded").and_then(|v| v.as_bool()).unwrap_or(false) {
            return Json(json!({"ok": true, "say": "已经在运行", "url": m.url}));
        }
    }
    if let Some(unit) = unit_for(&id) {
        let _ = std::process::Command::new("systemctl").args(["--user","start",&unit]).status();
        let url = if m.url.is_empty() { format!("http://127.0.0.1:{}", m.port) } else { m.url.clone() };
        for _ in 0..60 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let h = health_of(&url).await;
            if h["status"] == "ok" || h.get("loaded").and_then(|v| v.as_bool()).unwrap_or(false) {
                persist_instance_url(&app, &id, &url).await;
                return Json(json!({"ok": true, "url": url, "unit": unit, "say": format!("已通过 systemd 拉起（{}）", unit)}));
            }
        }
        return Json(json!({"ok": true, "url": url, "unit": unit, "say": format!("已执行 systemctl start {}，但 120 s 内没等到 /health", unit)}));
    }
    let (bin, args) = match engines::build(&m) {
        Ok(v) => v,
        Err(e) => return Json(json!({"ok": false, "say": e})),
    };
    {
        let mut kids = app.children.lock().await;
        if let Some(ch) = kids.get_mut(&id) {
            match ch.try_wait() {
                Ok(Some(_)) => { kids.remove(&id); }        // 已经退出的旧句柄，清掉重拉
                Ok(None) => return Json(json!({"ok": true, "say": "已经在运行"})),
                Err(_) => { kids.remove(&id); }
            }
        }
    }
    let mut cmd = tokio::process::Command::new(&bin);
    cmd.args(&args);
    // 显卡选择：gpu0 / gpu1 / dual → CUDA_VISIBLE_DEVICES
    let g = m.gpu.to_lowercase();
    let vis = if g.contains("dual") || g.contains("0,1") { Some("0,1".to_string()) }
        else if g.contains("1") { Some("1".to_string()) }
        else if g.contains("0") { Some("0".to_string()) }
        else { None };
    // basalt 在 config 的 models[].gpu 里选卡；再设 CUDA_VISIBLE_DEVICES 会让编号错位（gpu1→越界）
    if let Some(v) = vis { if m.engine != "basalt" { cmd.env("CUDA_VISIBLE_DEVICES", v); } }
    if bin.contains("llama-prism") {
        cmd.env("LD_LIBRARY_PATH", "/data/opt/cuda-13.1/usr/local/cuda-13.1/lib64:/data/opt/llama-prism");
    }
    if bin.contains("/basalt") {
        let cuda = "/data/opt/cuda-13.1/usr/local/cuda-13.1/lib64";
        let old = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
        cmd.env("LD_LIBRARY_PATH", if old.is_empty() { cuda.to_string() } else { format!("{cuda}:{old}") });
        let runp = moe_home().join("run");
        let _ = std::fs::create_dir_all(&runp);
        let logp = runp.join(format!("{id}.log")).to_string_lossy().to_string();
        if let Ok(f) = std::fs::File::create(&logp) {
            if let Ok(f2) = f.try_clone() {
                cmd.stdout(Stdio::from(f)); cmd.stderr(Stdio::from(f2));
            }
        }
    } else {
        let runp = moe_home().join("run");
        let _ = std::fs::create_dir_all(&runp);
        let logp = runp.join(format!("{id}.log")).to_string_lossy().to_string();
        if let Ok(f) = std::fs::File::create(&logp) {
            if let Ok(f2) = f.try_clone() { cmd.stdout(Stdio::from(f)); cmd.stderr(Stdio::from(f2)); }
            else { cmd.stdout(Stdio::null()).stderr(Stdio::null()); }
        } else { cmd.stdout(Stdio::null()).stderr(Stdio::null()); }
    }
    match cmd.spawn() {
        Ok(ch) => {
            let pid = ch.id();
            app.children.lock().await.insert(id.clone(), ch);
            // 等就绪：URL 已知时轮询 /health，最多 180 s
            let url = if m.url.is_empty() { format!("http://127.0.0.1:{}", if m.port == 0 { 8081 } else { m.port }) } else { m.url.clone() };
            for _ in 0..90 {
                tokio::time::sleep(Duration::from_secs(2)).await;
                let h = health_of(&url).await;
                if h["status"] == "ok" || h.get("loaded").and_then(|v| v.as_bool()).unwrap_or(false) {
                    persist_instance_url(&app, &id, &url).await;
                    return Json(json!({"ok": true, "pid": pid, "url": url, "cmdline": format!("{bin} {}", args.join(" "))}));
                }
            }
            Json(json!({"ok": true, "pid": pid, "url": url, "say": "进程已拉起，但 180 s 内没等到 /health", "cmdline": format!("{bin} {}", args.join(" "))}))
        }
        Err(e) => Json(json!({"ok": false, "say": format!("启动失败：{e}"), "cmdline": format!("{bin} {}", args.join(" "))})),
    }
}

async fn api_preview(State(app): State<Arc<App>>, AxPath(id): AxPath<String>) -> Json<Value> {
    let list = app.instances.lock().await.clone();
    match list.into_iter().find(|x| x.id == id) {
        Some(m) => Json(engines::preview(&m)),
        None => Json(json!({"ok": false, "say": "没有这个实例"})),
    }
}

async fn api_stop(State(app): State<Arc<App>>, AxPath(id): AxPath<String>) -> Json<Value> {
    let mut kids = app.children.lock().await;
    if let Some(mut ch) = kids.remove(&id) {
        let _ = ch.start_kill();
        return Json(json!({"ok": true, "say": "已结束 MoeStrata 拉起的进程"}));
    }
    drop(kids);
    if let Some(unit) = unit_for(&id) {
        let st = std::process::Command::new("systemctl").args(["--user","stop",&unit]).status();
        return Json(json!({"ok": st.map(|s| s.success()).unwrap_or(false),
            "unit": unit, "say": format!("已通过 systemd 停止 {}", unit)}));
    }
    // 兜底：服务重启后子进程句柄会丢，但进程还在跑；按端口找 pid，并核对命令行属于这个实例
    let list = app.instances.lock().await.clone();
    let inst = list.iter().find(|x| x.id == id).cloned();
    if let Some(m) = inst {
        let port = if m.port == 0 { m.url.rsplit(':').next().and_then(|x| x.parse().ok()).unwrap_or(0) } else { m.port };
        if port != 0 {
            if let Ok(out) = std::process::Command::new("sh").arg("-c")
                .arg(format!("ss -ltnpH 'sport = :{port}' 2>/dev/null")).output() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(pid) = text.split("pid=").nth(1).and_then(|x| x.split(',').next()).and_then(|x| x.parse::<i32>().ok()) {
                    let cmd = std::fs::read(format!("/proc/{pid}/cmdline")).map(|b| String::from_utf8_lossy(&b).replace('\0', " ")).unwrap_or_default();
                    let mine = (!m.model_file.is_empty() && cmd.contains(&m.model_file)) || cmd.contains(&id) || cmd.contains("basalt");
                    if mine {
                        let _ = std::process::Command::new("kill").args(["-TERM", &pid.to_string()]).status();
                        return Json(json!({"ok": true, "pid": pid, "say": format!("已结束占用 {port} 端口的进程（pid {pid}）") }));
                    }
                }
            }
        }
    }
    Json(json!({"ok": false, "say": "没找到这个实例的进程或 systemd 单元；它可能是手动启动的，请先告诉我是怎么起的"}))
}

/// 修改实例参数（只接受白名单字段）
async fn api_patch_instance(State(app): State<Arc<App>>, AxPath(id): AxPath<String>, Json(body): Json<Value>) -> Json<Value> {
    let mut list = app.instances.lock().await;
    let Some(pos) = list.iter().position(|x| x.id == id) else {
        return Json(json!({"ok": false, "say": "没有这个实例"}));
    };
    let m = &mut list[pos];
    if let Some(v) = body["ctx"].as_u64() { m.ctx = v; }
    if let Some(v) = body["max_tokens"].as_u64() { m.max_tokens = v; }
    if let Some(v) = body["kv"].as_str() { m.kv = v.to_string(); }
    if let Some(v) = body["gpu"].as_str() { m.gpu = v.to_string(); }
    if let Some(v) = body["gpu_mode"].as_str() { m.gpu_mode = v.to_string(); }
    if let Some(v) = body["ncmoe"].as_i64() { m.ncmoe = v; }
    if let Some(v) = body["batch"].as_u64() { m.batch = v; }
    if let Some(v) = body["ubatch"].as_u64() { m.ubatch = v; }
    if let Some(v) = body["threads"].as_u64() { m.threads = v; }
    if let Some(v) = body["flash_attn"].as_bool() { m.flash_attn = v; }
    if let Some(v) = body["thinking"].as_bool() { m.thinking = v; }
    if let Some(v) = body["vision"].as_str() { m.vision = v.to_string(); }
    if let Some(v) = body["memory_table"].as_str() { m.memory_table = v.to_string(); }
    if let Some(v) = body["resident_gib"].as_u64() { m.resident_gib = v; }
    if let Some(v) = body["ram_keep_gib"].as_u64() { m.ram_keep_gib = v; }
    if let Some(v) = body["name"].as_str() { m.name = v.to_string(); }
    if let Some(v) = body["model_file"].as_str() { m.model_file = v.to_string(); }
    if let Some(v) = body["url"].as_str() { m.url = v.to_string(); }
    if let Some(v) = body["port"].as_u64() { m.port = v as u16; }
    if let Some(arr) = body["extra"].as_array() {
        m.extra = arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
    }
    let out = list[pos].clone();
    let saved = save_instances(&list);
    drop(list);
    Json(json!({"ok": saved.is_ok(), "instance": out, "say": if saved.is_ok() { "参数已保存，重启后生效" } else { "写入失败" }}))
}

// ---------------------------------------------------------------- market
#[derive(Deserialize)]
struct MarketQ {
    #[serde(default)] source: String,
    #[serde(default)] q: String,
    #[serde(default)] kind: String,
    #[serde(default)] vendor: String,
    #[serde(default)] author: String,
    #[serde(default)] sort: String,
    #[serde(default)] page: u32,
    #[serde(default)] mirror: bool,
}

fn classify(m: &Value) -> &'static str {
    let pipe = m["pipeline_tag"].as_str().unwrap_or("");
    let tags: Vec<&str> = m["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str()).collect()).unwrap_or_default();
    let has = |k: &str| tags.iter().any(|t| *t == k) || pipe == k;
    if has("lora") { return "lora"; }
    if has("text-to-video") || has("image-to-video") { return "main_video"; }
    if has("text-to-image") { return "main_image"; }
    if has("audio") || has("text-to-speech") || has("automatic-speech-recognition") { return "audio"; }
    if has("feature-extraction") || has("sentence-similarity") { return "encoder"; }
    if has("image-text-to-text") || has("image-to-text") { return "vision_eye"; }
    if has("text-generation") { return "reason_text"; }
    ""
}

fn row_of(m: &Value) -> Value {
    let id = m["modelId"].as_str().unwrap_or("");
    let author = id.split('/').next().unwrap_or("");
    let name = id.split('/').last().unwrap_or(id);
    json!({
        "id": id,
        "name": name,
        "author": author,
        "kind": classify(m),
        "downloads": m["downloads"].as_u64().unwrap_or(0),
        "likes": m["likes"].as_u64().unwrap_or(0),
        "updated": m["lastModified"].as_str().unwrap_or(""),
        "quantized": m["tags"].as_array().map(|a| a.iter().any(|t| t.as_str() == Some("gguf"))).unwrap_or(false),
        "gated": m["gated"].as_bool().unwrap_or(false) || m["gated"].as_str().map(|s| s != "false").unwrap_or(false),
    })
}

async fn hf_get(url: &str) -> Option<Value> {
    let c = client();
    let r = c.get(url).header("User-Agent", "MoeStrata/0.1").send().await.ok()?;
    if !r.status().is_success() { return None; }
    r.json::<Value>().await.ok()
}

async fn market_browse(q: &MarketQ) -> Value {
    let sort = match q.sort.as_str() { "new" => "lastModified", "likes" => "likes", _ => "downloads" };
    let kinds = ["all", ""];
    let mut search = q.q.clone();
    if !q.vendor.is_empty() { search = format!("{} {}", search, q.vendor); }
    if !q.author.is_empty() { search = format!("{} {}", search, q.author); }
    let url = format!("https://huggingface.co/api/models?search={}&sort={}&direction=-1&limit=60",
                      urlencoding(search.trim()), sort);
    let arr = hf_get(&url).await.unwrap_or_else(|| json!([]));
    let mut items: Vec<Value> = arr.as_array().map(|a| a.iter().map(row_of).collect()).unwrap_or_default();
    if q.kind != "" && q.kind != "all" { items.retain(|x| x["kind"] == q.kind.as_str()); }
    if !q.vendor.is_empty() {
        let v = q.vendor.to_lowercase();
        items.retain(|x| x["author"].as_str().unwrap_or("").to_lowercase() == v);
    }
    if !q.author.is_empty() {
        let a = q.author.to_lowercase();
        items.retain(|x| x["author"].as_str().unwrap_or("").to_lowercase() == a);
    }
    let _ = kinds;
    let page = q.page.max(1) as usize;
    let per = 24usize;
    let start = (page - 1) * per;
    let slice: Vec<Value> = items.iter().skip(start).take(per).cloned().collect();
    let mut merged = slice;
    let mut extra = json!({});
    let src = q.source.as_str();
    if src == "github" || src.is_empty() || src == "all" {
        let gh = market_github(&q.q, page as u32).await;
        if src == "github" { merged = gh; } else { merged.extend(gh); }
    }
    if src == "modelscope" || src == "all" {
        let ms = market_modelscope(&q.q, page as u32).await;
        if src == "modelscope" { merged = ms["items"].as_array().cloned().unwrap_or_default(); }
        else { merged.extend(ms["items"].as_array().cloned().unwrap_or_default()); }
        if ms["need_token"].as_bool().unwrap_or(false) { extra = json!({"need_token": true, "say": ms["say"]}); }
    }
    json!({"ok": true, "items": merged, "page": page, "total_hint": merged.len(),
           "source": src, "notice": extra,
           "pins": if page <= 1 { market_pins() } else { json!([]) }})
}

async fn market_feed() -> Value {
    let url = "https://huggingface.co/api/models?author=Qwen&sort=createdAt&direction=-1&limit=6";
    let arr = hf_get(url).await.unwrap_or_else(|| json!([]));
    let items: Vec<Value> = arr.as_array().map(|a| a.iter().map(row_of).collect()).unwrap_or_default();
    json!({"ok": true, "items": items})
}

fn gb(bytes: u64) -> f64 { bytes as f64 / 1024.0 / 1024.0 / 1024.0 }

async fn market_detail(id: &str) -> Value {
    let url = format!("https://huggingface.co/api/models/{id}?blobs=true");
    let Some(m) = hf_get(&url).await else {
        return json!({"ok": false, "say": "仓库没答话"});
    };
    let mut row = row_of(&json!({
        "modelId": m["id"].as_str().unwrap_or(id),
        "downloads": m["downloads"], "likes": m["likes"],
        "lastModified": m["lastModified"], "tags": m["tags"],
        "pipeline_tag": m["pipeline_tag"], "gated": m["gated"],
    }));
    let mut quants = vec![];
    let mut files: Vec<Value> = vec![];
    if let Some(sibs) = m["siblings"].as_array() {
        for f in sibs {
            let name = f["rfilename"].as_str().unwrap_or("");
            let size = f["size"].as_u64().unwrap_or(0);
            let low = name.to_lowercase();
            if size == 0 { continue; }
            files.push(json!({"name": name, "bytes": size, "gb": gb(size)}));
            if !low.contains("gguf") && !low.contains(".ninfer") && !low.contains(".basalt") { continue; }
            quants.push(json!({"name": name, "file": name, "bytes": size, "gb": gb(size)}));
        }
    }
    quants.sort_by(|a, b| a["bytes"].as_u64().cmp(&b["bytes"].as_u64()));
    quants.truncate(12);
    files.sort_by(|a, b| b["bytes"].as_u64().cmp(&a["bytes"].as_u64()));
    files.truncate(40);
    row["files"] = json!(files);
    row["quants"] = json!(quants);
    row["vlm"] = json!(m["pipeline_tag"] == "image-text-to-text");
    row["note"] = json!(m["cardData"]["model_name"].as_str().unwrap_or(""));
    row["sites"] = json!({"modelscope": false, "github": ""});
    json!({"ok": true, "item": row})
}

fn urlencoding(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b { b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
                  b' ' => out.push('+'),
                  _ => out.push_str(&format!("%{:02X}", b)) }
    }
    out
}


async fn market_github(q: &str, page: u32) -> Vec<Value> {
    // 没有关键词时给 GitHub 一份默认的 AI/模型开源项目列表，而不是空白
    let q = if q.trim().is_empty() { "topic:llm" } else { q };
    let url = format!("https://api.github.com/search/repositories?q={}&sort=stars&order=desc&per_page=12&page={}",
        urlencoding(q), page);
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(10))
        .user_agent("MoeStrata/0.3").build().unwrap();
    let Ok(r) = cli.get(&url).header("Accept", "application/vnd.github+json").send().await else { return vec![] };
    let Ok(j) = r.json::<Value>().await else { return vec![] };
    j["items"].as_array().cloned().unwrap_or_default().into_iter().map(|it| {
        let full = it["full_name"].as_str().unwrap_or("");
        json!({"id": full, "name": full.split('/').last().unwrap_or(full),
            "author": full.split('/').next().unwrap_or(""),
            "source": "github", "kind": "repo",
            "downloads": it["stargazers_count"].as_u64().unwrap_or(0),
            "likes": it["forks_count"].as_u64().unwrap_or(0),
            "updated": it["pushed_at"].as_str().unwrap_or(""),
            "desc": it["description"].as_str().unwrap_or(""),
            "lang": it["language"].as_str().unwrap_or(""),
            "url": it["html_url"].as_str().unwrap_or("")})
    }).collect()
}

fn ms_token() -> String {
    std::fs::read_to_string(paths::config("modelscope.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["token"].as_str().map(|s| s.to_string()))
        .unwrap_or_default()
}

fn ms_cookie() -> String {
    std::fs::read_to_string(paths::config("modelscope.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["cookie"].as_str().map(|s| s.to_string()))
        .unwrap_or_default()
}

async fn api_ms_token(Json(body): Json<Value>) -> Json<Value> {
    let tok = body["token"].as_str().unwrap_or("").to_string();
    let p = paths::config("modelscope.json"); let p = p.to_string_lossy().to_string();
    let mut old: Value = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!({}));
    if let Some(c) = body["cookie"].as_str() { old["cookie"] = json!(c); }
    if body.get("token").is_some() { old["token"] = json!(tok); }
    if let Some(d) = std::path::Path::new(&p).parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(&p, old.to_string());
    Json(json!({"ok": true, "say": if tok.is_empty() { "已清空魔搭 token" } else { "已保存魔搭 token" }}))
}

async fn api_ms_token_get() -> Json<Value> {
    let t = ms_token();
    Json(json!({"ok": true, "has_token": !t.is_empty(), "len": t.len()}))
}

/// 给 HF 仓库文件找可用源。优先级：魔搭 > HuggingFace > hf-mirror。
/// 返回 (可用源列表, 只是网络抖动没探通的源名)——抖动的源不该被当成「不存在」。
async fn hf_sources(repo: &str, file: &str) -> (Vec<(String, String)>, Vec<String>) {
    let enc = |x: &str| urlencoding(x);
    let cands = vec![
        ("modelscope".to_string(), format!("https://modelscope.cn/models/{repo}/resolve/main/{}", enc(file)), 3),
        ("modelscope".to_string(), format!("https://modelscope.cn/models/{repo}/resolve/master/{}", enc(file)), 3),
        ("hf-mirror".to_string(), format!("https://hf-mirror.com/{repo}/resolve/main/{}", enc(file)), 2),
        ("huggingface".to_string(), format!("https://huggingface.co/{repo}/resolve/main/{}", enc(file)), 1),
    ];
    let mut ok: Vec<(i32, String, String)> = vec![];
    let mut flaky: Vec<String> = vec![];
    for (name, url, rank) in cands {
        // 与下载器同款客户端：魔搭/hf-mirror 绕过 Clash TUN 假 IP 直连；自建客户端会超时导致「找不到源」
        let cli = assets::client_for(&url, 15);
        let mut got_ok = false;
        let mut transport = false;
        // hf-mirror 会 308 到 huggingface.co，链路瞬断（SSL/超时）很常见：连探 3 次再下结论
        for _try in 0..3 {
            match cli.get(&url).header("Range", "bytes=0-0").send().await {
                Ok(resp) => {
                    let st = resp.status();
                    if st == reqwest::StatusCode::NOT_FOUND || st == reqwest::StatusCode::FORBIDDEN
                        || st == reqwest::StatusCode::UNAUTHORIZED { transport = false; break; }
                    if !(st.is_success() || st == reqwest::StatusCode::PARTIAL_CONTENT) { continue; }
                    let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
                    if ct.contains("text/html") || ct.contains("application/json") { continue; }
                    let len = resp.headers().get("content-range").and_then(|v| v.to_str().ok())
                        .and_then(|v| v.rsplit('/').next().and_then(|x| x.parse::<u64>().ok()))
                        .or_else(|| resp.headers().get("content-length").and_then(|v| v.to_str().ok())
                            .and_then(|v| v.parse::<u64>().ok())).unwrap_or(0);
                    if len == 0 { continue; }
                    got_ok = true; break;
                }
                Err(_) => { transport = true; tokio::time::sleep(Duration::from_millis(800)).await; }
            }
        }
        if got_ok { ok.push((rank, name, url)); }
        else if transport { flaky.push(name); }
    }
    ok.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Vec<(String, String)> = vec![];
    let mut seen = std::collections::HashSet::new();
    for (_, n, u) in ok { if seen.insert(n.clone()) { out.push((n, u)); } }
    (out, flaky)
}

async fn api_model_download(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let repo = body["repo"].as_str().unwrap_or("").to_string();
    let file = body["file"].as_str().unwrap_or("").to_string();
    if repo.is_empty() || file.is_empty() { return Json(json!({"ok": false, "say": "缺 repo/file"})); }
    let (mut srcs, flaky) = hf_sources(&repo, &file).await;
    if srcs.is_empty() && flaky.iter().any(|h| h.contains("hf-mirror") || h.contains("huggingface")) {
        // 源是真实存在的，只是探测瞬间网络抖动（SSL/超时）：仍建任务，下载器会断点重试直到链路恢复
        srcs.push(("hf-mirror（网络抖动，下载器自动重试）".to_string(),
            format!("https://hf-mirror.com/{repo}/resolve/main/{}", urlencoding(&file))));
    }
    if srcs.is_empty() { return Json(json!({"ok": false, "say": "找不到可用下载源（大小校验不一致或无权限）"})); }
    let best = srcs[0].clone();
    let id = assets::start(app.jobs.clone(), "models".into(), file.clone(), best.1.clone()).await;
    Json(json!({"ok": true, "id": id, "source": best.0, "url": best.1,
        "sources": srcs.iter().map(|(n,_)| n.clone()).collect::<Vec<_>>(),
        "say": format!("已开始下载（源：{}）", best.0)}))
}

async fn market_modelscope(q: &str, page: u32) -> Value {
    // ModelScope 的公开 OpenAPI（无需登录）：/openapi/v1/models
    let url = format!(
        "https://modelscope.cn/openapi/v1/models?page_size=12&page_number={}&sort=downloads&search={}",
        page.max(1), urlencoding(q));
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(15))
        .user_agent("MoeStrata/0.4").build().unwrap();
    let mut rb = cli.get(&url);
    let tok = ms_token();
    if !tok.is_empty() { rb = rb.header("Authorization", format!("Bearer {tok}")); }
    let Ok(r) = rb.send().await else { return json!({"ok": false, "items": [], "say": "魔搭没答话"}); };
    let j: Value = r.json().await.unwrap_or(json!({}));
    if j["success"].as_bool() == Some(false) {
        return json!({"ok": false, "items": [], "say": j["message"].as_str().unwrap_or("魔搭拒绝请求")});
    }
    let arr = j["data"]["models"].as_array().cloned().unwrap_or_default();
    let items: Vec<Value> = arr.into_iter().map(|m| {
        let id = m["id"].as_str().unwrap_or("").to_string();
        let author = id.split('/').next().unwrap_or("").to_string();
        let name = m["display_name"].as_str().filter(|x| !x.is_empty())
            .map(|x| x.to_string())
            .unwrap_or_else(|| id.split('/').last().unwrap_or(&id).to_string());
        let tasks: Vec<String> = m["tasks"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
        let has = |k: &str| tasks.iter().any(|t| t == k);
        let kind = if has("text-to-image") { "main_image" }
            else if has("text-to-video") || has("image-to-video") { "main_video" }
            else if has("image-text-to-text") || has("image-to-text") { "vision_eye" }
            else if has("text-generation") { "reason_text" }
            else if has("automatic-speech-recognition") || has("text-to-speech") { "audio" }
            else { "" };
        json!({
            "id": id, "name": name, "author": author, "source": "modelscope", "kind": kind,
            "downloads": m["downloads"].as_u64().unwrap_or(0),
            "likes": m["likes"].as_u64().unwrap_or(0),
            "updated": m["last_modified"].as_str().unwrap_or(""),
            "desc": m["description"].as_str().unwrap_or(""),
            "license": m["license"].as_str().unwrap_or(""),
            "quantized": false, "gated": false,
            "url": format!("https://modelscope.cn/models/{id}")
        })
    }).collect();
    json!({"ok": true, "items": items, "need_token": false})
}


fn walk_models(dir: &std::path::Path, depth: u8, out: &mut Vec<(String, u64, u64)>) {
    if depth == 0 { return; }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() { walk_models(&p, depth - 1, out); continue; }
        let n = e.file_name().to_string_lossy().to_lowercase();
        let model = n.ends_with(".basalt") || n.ends_with(".gguf") || n.ends_with(".ninfer");
        if !model || n.contains("mmproj") || n.contains("draft") || n.contains("-mtp") { continue; }
        let md = e.metadata().ok();
        let bytes = md.as_ref().map(|m| m.len()).unwrap_or(0);
        if bytes < 4 * 1024 * 1024 { continue; }
        let mt = md.and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        out.push((p.to_string_lossy().to_string(), bytes, mt));
    }
}

async fn api_recent_models(State(app): State<Arc<App>>) -> Json<Value> {
    let mut found: Vec<(String, u64, u64)> = vec![];
    let roots = [
        crate::storage::models_dir().join("downloads"),
        PathBuf::from("/data/models-basalt"),
        PathBuf::from("/data/models-gguf"),
    ];
    for r in roots { walk_models(&r, 3, &mut found); }
    found.sort_by(|a, b| b.2.cmp(&a.2));
    let insts = app.instances.lock().await.clone();
    let mut seen = std::collections::HashSet::new();
    let mut items = vec![];
    for (path, bytes, mt) in found {
        if !seen.insert(path.clone()) { continue; }
        let reg = insts.iter().find(|x| x.model_file == path).map(|x| x.id.clone());
        items.push(json!({
            "name": std::path::Path::new(&path).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(),
            "path": path, "bytes": bytes, "mtime": mt,
            "registered": reg.clone().unwrap_or_default()
        }));
        if items.len() >= 12 { break; }
    }
    Json(json!({"ok": true, "items": items}))
}

async fn api_market_readme(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").cloned().unwrap_or_default();
    if id.is_empty() { return Json(json!({"ok": false, "say": "缺 id"})); }
    let src = q.get("source").map(|s| s.as_str()).unwrap_or("hf");
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().unwrap();
    if src == "modelscope" {
        let tok = ms_token();
        let url = format!("https://modelscope.cn/api/v1/models/{id}/repo?Revision=master&FilePath=README.md");
        let mut r = cli.get(&url);
        if !tok.is_empty() { r = r.header("Authorization", format!("Bearer {tok}")); }
        if let Ok(resp) = r.send().await {
            if let Ok(t) = resp.text().await {
                return Json(json!({"ok": true, "md": t, "source": "modelscope"}));
            }
        }
        return Json(json!({"ok": false, "say": "魔搭没返回 README"}));
    }
    let url = format!("https://huggingface.co/{id}/raw/main/README.md");
    match cli.get(&url).send().await {
        Ok(r) if r.status().is_success() => {
            let t = r.text().await.unwrap_or_default();
            Json(json!({"ok": true, "md": t, "source": "hf"}))
        }
        _ => Json(json!({"ok": false, "say": "这个仓库没有 README.md"})),
    }
}

async fn api_translate(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let text = body["text"].as_str().unwrap_or("").to_string();
    let to = body["to"].as_str().unwrap_or("zh").to_string();
    if text.trim().is_empty() { return Json(json!({"ok": false, "say": "没有要翻译的内容"})); }
    let lang = match to.as_str() {
        "zh" => "Simplified Chinese", "en" => "English", "hi" => "Hindi", "es" => "Spanish",
        "ar" => "Arabic", "fr" => "French", "ru" => "Russian", "bn" => "Bengali",
        "pt" => "Portuguese", "de" => "German", _ => "Simplified Chinese",
    };
    let list = app.instances.lock().await.clone();
    let Some(inst) = list.into_iter().find(|m| !m.url.is_empty()) else {
        return Json(json!({"ok": false, "say": "没有可用实例来翻译"}));
    };
    let served = served_model(&inst.url).await.unwrap_or_else(|| inst.id.clone());
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(300)).build().unwrap();
    let mut out = String::new();
    // 分块翻译，避免长 README 超上下文
    let chars: Vec<char> = text.chars().collect();
    let chunks: Vec<String> = chars.chunks(3000).map(|c| c.iter().collect()).collect();
    for (i, ch) in chunks.iter().enumerate() {
        let prompt = format!("把下面的 Markdown 文档翻译成{lang}，保留 Markdown 结构、代码块、链接与图片地址不变，只输出译文：\n\n{ch}");
        let body = json!({"model": served, "stream": false, "max_tokens": 4096,
            "messages": [{"role": "user", "content": prompt}]});
        let resp = cli.post(format!("{}/v1/chat/completions", inst.url.trim_end_matches('/')))
            .json(&body).send().await;
        match resp {
            Ok(r) => {
                let j: Value = r.json().await.unwrap_or(json!({}));
                let c = j["choices"][0]["message"]["content"].as_str().unwrap_or("");
                if c.is_empty() { return Json(json!({"ok": false, "say": format!("第 {} 段翻译失败", i + 1)})); }
                out.push_str(c);
                if i + 1 < chunks.len() { out.push_str("\n\n"); }
            }
            Err(e) => return Json(json!({"ok": false, "say": e.to_string()})),
        }
    }
    Json(json!({"ok": true, "text": out, "lang": to, "model": inst.id}))
}

fn market_pins() -> Value {
    json!([
        {"id":"WaveCut/Ternary-Bonsai-2.5-27B-PQ2_0-NInfer-v3","name":"Ternary-Bonsai-2.5-27B PQ2_0 · NInfer v3",
         "author":"WaveCut","kind":"reason_mm","size_gib":7.37,"file":"Ternary-Bonsai-2.5-27B-PQ2_0-ninfer-v3.ninfer",
         "note":"NInfer-all 专用 pack（2.125 bit），自带 MTP 头 + 视觉塔；README 实测 3090 92.8 / MTP 189 tok/s",
         "tags":["ninfer","ternary","mtp","vision","bonsai"]},
        {"id":"WaveCut/Ternary-Bonsai-2.5-27B-PTQ1_0-NInfer-v3","name":"Ternary-Bonsai-2.5-27B PTQ1_0 · NInfer v3",
         "author":"WaveCut","kind":"reason_mm","size_gib":6.17,"file":"Ternary-Bonsai-2.5-27B-PTQ1_0-ninfer-v3.ninfer",
         "note":"同模型的 PTQ1 形态：单请求无草稿更快、窗口更省显存；与 PQ2 二选一",
         "tags":["ninfer","ternary","ptq1","bonsai"]}
    ])
}

async fn api_market(Query(q): Query<MarketQ>) -> Json<Value> {
    Json(market_browse(&q).await)
}

async fn api_market_feed() -> Json<Value> { Json(market_feed().await) }

async fn api_market_detail(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let id = q.get("id").cloned().unwrap_or_default();
    if id.is_empty() { return Json(json!({"ok": false, "say": "要指明哪个仓库"})); }
    Json(market_detail(&id).await)
}

// ---------------------------------------------------------------- 记忆表目录（Engram/PLE）

/// 已收录的记忆表：按模型厂商归类；只保留实际能列到公开文件的条目。
/// 想加新厂商/新模型，往这里补一条即可（repos 按优先顺序探测）。
fn memtable_catalog() -> Vec<Value> {
    vec![
        json!({
            "id": "qwen38-flash-next-ple",
            "vendor": "qwen", "vendor_label": "阿里通义 Qwen",
            "model": "Qwen3.8-Flash-Next", "kind": "ple", "prefix": "ple-table/", "match": ["qwen3.8"],
            "repos": ["AxonZeta/Qwen3.8-Flash-Next-AZ-Focus-INT4"],
            "note": "官方 PLE 表 33 个分片；basalt 重建时并入 per_layer_token_embd 段"
        }),
        json!({
            "id": "deepseek-v41-engram",
            "vendor": "deepseek", "vendor_label": "DeepSeek",
            "model": "DeepSeek-V4.1-Flash", "kind": "engram", "prefix": "", "match": ["deepseek-v4.1", "deepseek41"],
            "repos": ["deepseek-ai/DeepSeek-V4.1-Flash", "nvidia/DeepSeek-V4.1-Flash-1017-NVFP4",
                      "jesdga/DeepSeek-V4.1-Flash-Basalt"],
            "note": "Engram 表；目前随整套 checkpoint 分发，出现独立文件会自动收录"
        }),
        json!({
            "id": "hy4-flash-engram",
            "vendor": "tencent", "vendor_label": "腾讯混元 Hunyuan",
            "model": "Hy4-flash", "kind": "engram", "prefix": "", "match": ["hy4"],
            "repos": ["tencent/Hy4-flash", "jesdga/Hy4-flash-Basalt"],
            "note": "Engram 表；目前随 basalt 包分发，出现独立文件会自动收录"
        }),
    ]
}

/// 解析一条目录条目：返回 (仓库, [(文件, 字节)])
async fn memtable_files(entry: &Value) -> Option<(String, Vec<(String, u64)>)> {
    let kind = entry["kind"].as_str().unwrap_or("engram");
    let prefix = entry["prefix"].as_str().unwrap_or("").to_lowercase();
    for repo in entry["repos"].as_array()? {
        let Some(repo) = repo.as_str() else { continue };
        let Some(v) = hf_model_json(repo).await else { continue };
        let mut files: Vec<(String, u64)> = vec![];
        for s in v["siblings"].as_array().cloned().unwrap_or_default() {
            let f = s["rfilename"].as_str().unwrap_or("");
            let fl = f.to_lowercase();
            let want = if kind == "ple" {
                !prefix.is_empty() && fl.starts_with(&prefix) && fl.ends_with(".safetensors")
            } else {
                fl.contains("engram") && (fl.ends_with(".safetensors") || fl.ends_with(".bin")
                    || fl.ends_with(".gguf") || fl.ends_with(".pt"))
            };
            if !want { continue; }
            let size = s["size"].as_u64().or_else(|| s["lfs"]["size"].as_u64()).unwrap_or(0);
            files.push((f.to_string(), size));
        }
        if !files.is_empty() {
            files.sort();
            return Some((repo.to_string(), files));
        }
    }
    None
}

async fn api_market_memtables(State(app): State<Arc<App>>) -> Json<Value> {
    // 各厂商仓库并行探测，避免串行等 401/无文件仓库
    let entries = memtable_catalog();
    let futs: Vec<_> = entries.into_iter().map(|e| async move {
        let got = memtable_files(&e).await;
        (e, got)
    }).collect();
    let mut items = vec![];
    for (e, got) in futures_util::future::join_all(futs).await {
        let Some((repo, files)) = got else { continue };
        let bytes: u64 = files.iter().map(|(_, s)| *s).sum();
        let hints: Vec<String> = e["match"].as_array().map(|a| a.iter()
            .filter_map(|x| x.as_str().map(|s| s.to_lowercase())).collect()).unwrap_or_default();
        let inst = {
            let list = app.instances.lock().await;
            list.iter().find(|x| {
                let f = x.model_file.to_lowercase();
                hints.iter().any(|h| f.contains(h.as_str()))
            }).cloned()
        };
        let installed = inst.as_ref().map(|x| {
            tuner::engram_info(&x.model_file, &x.engine)["present"].as_bool() == Some(true)
        }).unwrap_or(false);
        items.push(json!({
            "id": e["id"], "vendor": e["vendor"], "vendor_label": e["vendor_label"],
            "model": e["model"], "kind": e["kind"], "note": e["note"],
            "repo": repo, "files": files.len(), "bytes": bytes, "gib": gb(bytes),
            "dest": memtable_dest_dir(&app, &e).await.display().to_string(),
            "installed": installed,
        }));
    }
    let dir = storage::models_dir().join("memtables");
    Json(json!({"ok": true, "items": items, "dir": dir.display().to_string()}))
}

/// 记忆表默认落到「模型目录」：本地有对应实例就放它的 engram-dl，否则放模型盘的 memtables。
async fn memtable_dest_dir(app: &Arc<App>, entry: &Value) -> PathBuf {
    let hints: Vec<String> = entry["match"].as_array().map(|a| a.iter()
        .filter_map(|x| x.as_str().map(|s| s.to_lowercase())).collect()).unwrap_or_default();
    let parent = {
        let list = app.instances.lock().await;
        list.iter().find(|x| {
            let f = x.model_file.to_lowercase();
            hints.iter().any(|h| f.contains(h.as_str()))
        }).and_then(|x| std::path::Path::new(&x.model_file).parent().map(|p| p.to_path_buf()))
    };
    if let Some(p) = parent { return p.join("engram-dl"); }
    storage::models_dir().join("memtables")
        .join(entry["vendor"].as_str().unwrap_or("other"))
        .join(entry["id"].as_str().unwrap_or("table"))
}

async fn run_memtable_download(app: Arc<App>, key: String, entry: Value) {
    let Some((repo, files)) = memtable_files(&entry).await else {
        tune_set(&app, &key, json!({"phase":"failed","say":"没有可下载的记忆表文件"})).await;
        return;
    };
    let dir = memtable_dest_dir(&app, &entry).await;
    let table_id = entry["id"].as_str().unwrap_or("memtable");
    let label = format!("{} · {}", entry["vendor_label"].as_str().unwrap_or(""),
        entry["model"].as_str().unwrap_or(""));
    let total_bytes: u64 = files.iter().map(|(_, s)| *s).sum();
    let n = files.len();
    tune_set(&app, &key, json!({
        "total": n, "bytes_total": total_bytes, "dir": dir.display().to_string(),
        "model": entry["model"], "kind": entry["kind"]
    })).await;
    tune_ev(&app, &key, Some("下载记忆表".into()),
        format!("{} · {} 个分片（{}），存到 {}", label, n, fmt_bytes(total_bytes), dir.display())).await;
    let (ok, got) = run_mem_shards(&app, &key, table_id, &label, &repo, &files, &dir).await;
    let say = format!("记忆表分片就绪：{}/{}，{}，位于 {}", ok, n, fmt_bytes(got), dir.display());
    tune_ev(&app, &key, Some("完成".into()), say.clone()).await;
    tune_set(&app, &key, json!({"phase":"done","say":say})).await;
}

async fn api_market_memtable_download(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("").to_string();
    let Some(entry) = memtable_catalog().into_iter().find(|e| e["id"] == id.clone()) else {
        return Json(json!({"ok":false,"say":"目录里没有这条记忆表"}));
    };
    let key = format!("memtable:{id}");
    {
        let mut m = app.tune.lock().await;
        if m.get(&key).and_then(|v| v["phase"].as_str()) == Some("running") {
            return Json(json!({"ok":true,"already":true}));
        }
        m.insert(key.clone(), json!({"phase":"running","done":0,"total":0,"bytes":0,"bytes_total":0,
            "current":"准备中","started":unix_secs(),"log":[]}));
    }
    let app2 = app.clone();
    let key2 = key.clone();
    tokio::spawn(async move { run_memtable_download(app2, key2, entry).await; });
    Json(json!({"ok":true,"started":true}))
}

async fn api_market_memtable_status(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let key = format!("memtable:{}", q.get("id").cloned().unwrap_or_default());
    Json(app.tune.lock().await.get(&key).cloned().unwrap_or(json!({"phase":"idle"})))
}


// ---------------------------------------------------------------- 网关：/v1 统一入口
use sha2::{Digest, Sha256};
use tokio_stream::wrappers::ReceiverStream;

/// 模型名 → 实例。先按 id，再按引擎实际加载的模型名。
async fn pick_instance(app: &App, wanted: &str) -> Option<Instance> {
    let list = app.instances.lock().await.clone();
    if let Some(m) = list.iter().find(|x| x.id == wanted || x.name == wanted) {
        return Some(m.clone());
    }
    for m in list.iter() {
        if m.url.is_empty() { continue; }
        if let Some(served) = served_model(&m.url).await {
            if served == wanted { return Some(m.clone()); }
        }
    }
    list.into_iter().next()
}

fn cache_key(body: &Value, headers: &HeaderMap) -> String {
    for h in ["x-session-id", "x-conversation-id", "x-thread-id"] {
        if let Some(v) = headers.get(h).and_then(|v| v.to_str().ok()) {
            if !v.is_empty() { return v.chars().take(120).collect(); }
        }
    }
    let msgs = body["messages"].as_array().cloned().unwrap_or_default();
    let head = json!([msgs.get(0), msgs.get(1)]);
    let mut h = Sha256::new();
    h.update(head.to_string().as_bytes());
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("ms-{}", &hex[..24])
}

// ---------------------------------------------------------------- 团队实时事件总线
fn live_tx() -> &'static tokio::sync::broadcast::Sender<Value> {
    static TX: std::sync::OnceLock<tokio::sync::broadcast::Sender<Value>> = std::sync::OnceLock::new();
    TX.get_or_init(|| tokio::sync::broadcast::channel(1024).0)
}
fn live_emit(v: Value) { let _ = live_tx().send(v); }
/// 外部客户端（DSH 等）没有会话 id 时，用 system+首条 user 做稳定指纹。
fn looks_meta_title(t: &str) -> bool {
    let t = t.trim();
    if t.is_empty() { return true; }
    if t.starts_with("<acp") || t.starts_with("Attached image") || t.starts_with("Tool result")
        || t.starts_with("Current runtime context") || t.starts_with("The approval policy")
        || t.starts_with("Time sampled") || t.starts_with("Elapsed since") {
        return true;
    }
    let first = t.split_whitespace().next().unwrap_or("");
    first.len() > 1 && first.starts_with('m') && first[1..].chars().all(|c| c.is_ascii_digit())
}
/// 去掉 harness 注入的元信息（<acp ...>、时间戳行），只留真正的用户文本。
fn clean_user_text(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for ch in s.chars() {
        if ch == '<' { depth += 1; continue; }
        if ch == '>' && depth > 0 { depth -= 1; continue; }
        if depth == 0 { out.push(ch); }
    }
    let mut keep = String::new();
    for line in out.lines() {
        let l = line.trim();
        if l.is_empty() { continue; }
        if l.starts_with("Time sampled") || l.starts_with("Elapsed since") { continue; }
        keep.push_str(l); keep.push('\n');
    }
    keep.trim().chars().take(60).collect()
}
fn conv_key(body: &Value) -> String {
    let msgs = body["messages"].as_array().cloned().unwrap_or_default();
    // 只锚定 system + 第一条真正的用户任务；时间/运行时上下文每一轮都在变，
    // 拿它们做哈希会导致每轮都新建一个会话。
    let mut base = String::new();
    if let Some(sys) = msgs.first() { base.push_str(&sys.to_string()); }
    let task = msgs.iter().filter(|m| m["role"].as_str() == Some("user"))
        .map(|m| clean_user_text(&msg_text(&m["content"])))
        .find(|t| !t.is_empty() && !looks_meta_title(t));
    match task {
        Some(t) => base.push_str(&t),
        None => { if let Some(m1) = msgs.get(1) { base.push_str(&m1.to_string()); } }
    }
    let mut h = Sha256::new();
    h.update(base.as_bytes());
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("ext-{}", &hex[..20])
}

/// GET /api/team/live：把团队（包括 /v1 外部客户端触发的）活动实时推给工作站 UI。
async fn api_team_live() -> Response {
    let mut rx = live_tx().subscribe();
    let (tx, out_rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(256);
    tokio::spawn(async move {
        tx_json(&tx, json!({"kind": "hello"})).await;
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        loop {
            tokio::select! {
                _ = tick.tick() => {
                    if tx.send(Ok(axum::body::Bytes::from_static(b": ping\n\n"))).await.is_err() { break; }
                }
                r = rx.recv() => match r {
                    Ok(v) => tx_json(&tx, v).await,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
        }
    });
    let body = Body::from_stream(ReceiverStream::new(out_rx));
    Response::builder().status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache").body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

// ---------------------------------------------------------------- AI 智能体团队
fn team_ws_path() -> std::path::PathBuf { paths::config("team-ws.json") }
fn load_team_ws() -> serde_json::Map<String, Value> {
    std::fs::read_to_string(team_ws_path()).ok()
        .and_then(|t| serde_json::from_str::<serde_json::Map<String, Value>>(&t).ok())
        .unwrap_or_default()
}
fn save_team_ws(team: &str, ws: &str) {
    let mut m = load_team_ws();
    if m.get(team).and_then(|v| v.as_str()) == Some(ws) { return; }
    m.insert(team.to_string(), json!(ws));
    let p = team_ws_path();
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(&p, serde_json::to_string_pretty(&m).unwrap_or_default());
}
fn cwd_of(msgs: &[Value]) -> Option<std::path::PathBuf> {
    for m in msgs {
        if m["role"].as_str() != Some("user") { continue; }
        let t = msg_text(&m["content"]);
        let Some(i) = t.find("Current working directory:") else { continue };
        let rest = t[i + "Current working directory:".len()..].trim();
        let rest = rest.trim_start_matches(|c: char| c == '"' || c == '`' || c == ' ');
        let end = rest.find('"').unwrap_or(rest.len());
        let p = rest[..end].trim();
        if p.starts_with('/') { return Some(std::path::PathBuf::from(p)); }
    }
    None
}
/// 把 DSH 的工作目录变成一个 MoeStrata 工作区：同名目录若不存在就做成指向真实目录的软链。
fn ensure_ws_for_cwd(cwd: &std::path::Path) -> Option<String> {
    let home = std::env::var("HOME").ok().map(std::path::PathBuf::from)?;
    let root = crate::paths::home().join("workspace");
    if cwd == home || cwd == root || !cwd.is_dir() { return None; }
    let allowed = cwd.starts_with("/home/") || cwd.starts_with("/data/");
    if !allowed { return None; }
    let name = cwd.file_name()?.to_string_lossy().to_string();
    let name = name.replace('/', "").replace('\\', "").replace("..", "").chars().take(40).collect::<String>();
    if name.is_empty() { return None; }
    let link = root.join(&name);
    if !link.exists() {
        let _ = std::fs::create_dir_all(&root);
        #[cfg(unix)] { let _ = std::os::unix::fs::symlink(cwd, &link); }
        #[cfg(not(unix))] { let _ = std::fs::create_dir_all(&link); }
    }
    Some(name)
}
fn team_ws_of(id: &str) -> String {
    load_team_ws().get(id).and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_else(|| "默认工作区".into())
}
fn workspace_dir(ws: &str) -> std::path::PathBuf {
    let root = crate::paths::home().join("workspace");
    if ws.is_empty() || ws == "默认工作区" { root } else { root.join(ws) }
}
async fn api_team_ws() -> Json<Value> { Json(json!(load_team_ws())) }
async fn api_team_ws_set(Json(b): Json<Value>) -> Json<Value> {
    let team = b["team"].as_str().unwrap_or("").to_string();
    let ws = b["ws"].as_str().unwrap_or("默认工作区").to_string();
    if team.is_empty() { return Json(json!({"ok": false, "say": "缺 team"})); }
    let mut m = load_team_ws(); m.insert(team.clone(), json!(ws));
    let p = team_ws_path();
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(&p, serde_json::to_string_pretty(&m).unwrap_or_default());
    Json(json!({"ok": true, "team": team, "ws": ws}))
}

fn teams_path() -> std::path::PathBuf { paths::config("teams.json") }
fn load_teams() -> Vec<Value> {
    std::fs::read_to_string(teams_path()).ok()
        .and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok()).unwrap_or_default()
}
fn save_teams(list: &[Value]) {
    let p = teams_path();
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(&p, serde_json::to_string_pretty(list).unwrap_or_default());
}
async fn team_ep(app: &Arc<App>, m: &Value) -> Result<(String, String, String), String> {
    let src = m["source"].as_str().unwrap_or("");
    if let Some(id) = src.strip_prefix("local:") {
        let list = app.instances.lock().await.clone();
        let inst = list.into_iter().find(|x| x.id == id).ok_or("成员实例不存在")?;
        if inst.url.is_empty() { return Err(format!("{id} 没有地址（先拉起）")); }
        let model = m["model"].as_str().filter(|x| !x.is_empty()).map(|x| x.to_string())
            .or_else(|| None).unwrap_or_else(|| inst.id.clone());
        let model = if m["model"].as_str().unwrap_or("").is_empty() {
            served_model(&inst.url).await.unwrap_or(model)
        } else { model };
        return Ok((format!("{}/v1/chat/completions", inst.url.trim_end_matches('/')), model, String::new()));
    }
    if let Some(id) = src.strip_prefix("cloud:") {
        let c = load_cloud().into_iter().find(|x| x.id == id).ok_or("云端 provider 不存在")?;
        let (base, _h) = cloud_auth(&c);
        let model = m["model"].as_str().filter(|x| !x.is_empty()).map(|x| x.to_string()).unwrap_or(c.model.clone());
        return Ok((format!("{}/chat/completions", base.trim_end_matches('/')), model, c.api_key.clone()));
    }
    Err("未知成员来源".into())
}
async fn team_call(ep: &(String, String, String), system: &str, user: &str, max: u64) -> Result<(String, u64, f64, String), String> {
    let mut body = json!({"model": ep.1, "stream": false, "max_tokens": max, "temperature": 0.3,
        "chat_template_kwargs":{"enable_thinking": true}, "reasoning_effort":"high",
        "messages":[{"role":"system","content":system},{"role":"user","content":user}]});
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(600)).build().map_err(|e| e.to_string())?;
    let mut r = cli.post(&ep.0).json(&body);
    if !ep.2.is_empty() { r = r.header("Authorization", format!("Bearer {}", ep.2)); }
    let mut resp = r.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        // 模板不支持 thinking：去掉后重试一次
        if let Some(o)=body.as_object_mut(){ o.remove("chat_template_kwargs"); o.remove("reasoning_effort"); }
        let mut r2 = cli.post(&ep.0).json(&body);
        if !ep.2.is_empty() { r2 = r2.header("Authorization", format!("Bearer {}", ep.2)); }
        resp = r2.send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() { return Err(format!("{}", resp.status())); }
    }
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    let text = v["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string();
    let reasoning = v["choices"][0]["message"]["reasoning_content"].as_str().unwrap_or("").to_string();
    let tok = v["usage"]["completion_tokens"].as_u64().unwrap_or(0);
    let ms = v["timings"]["predicted_ms"].as_f64().unwrap_or(0.0);
    Ok((text, tok, ms, reasoning))
}
async fn api_teams_get() -> Json<Value> { Json(json!({"ok": true, "teams": load_teams()})) }
async fn api_teams_save(Json(body): Json<Value>) -> Json<Value> {
    let mut t = body.get("team").cloned().unwrap_or(body);
    if t["id"].as_str().unwrap_or("").is_empty() {
        t["id"] = json!(format!("t{}", unix_secs()));
    }
    if t["name"].as_str().unwrap_or("").is_empty() { return Json(json!({"ok": false, "say": "团队要起个名字"})); }
    let mut list = load_teams();
    if let Some(p) = list.iter().position(|x| x["id"] == t["id"]) { list[p] = t.clone(); } else { list.push(t.clone()); }
    save_teams(&list);
    Json(json!({"ok": true, "team": t}))
}
async fn api_teams_delete(Json(body): Json<Value>) -> Json<Value> {
    let id = body["id"].as_str().unwrap_or("");
    let mut list = load_teams(); list.retain(|x| x["id"].as_str() != Some(id));
    save_teams(&list); Json(json!({"ok": true}))
}
fn msg_text(v: &Value) -> String {
    if let Some(s) = v.as_str() { return s.to_string(); }
    if let Some(a) = v.as_array() {
        return a.iter().filter_map(|p| p["text"].as_str().or_else(|| p["content"].as_str())).collect::<Vec<_>>().join("");
    }
    String::new()
}
fn team_has_role(m: &Value, r: &str) -> bool {
    if let Some(a) = m["roles"].as_array() { if a.iter().any(|x| x.as_str() == Some(r)) { return true; } }
    m["role"].as_str() == Some(r)
}
async fn tx_json(tx: &tokio::sync::mpsc::Sender<Result<axum::body::Bytes, std::io::Error>>, v: Value) {
    let _ = tx.send(Ok(axum::body::Bytes::from(format!("data: {}\n\n", v)))).await;
}
async fn team_verifier_stream(ep: &(String, String, String), cid: &str, nname: &str, member: &str, sys: &str, user: &str,
    forward_content: bool, tx: &tokio::sync::mpsc::Sender<Result<axum::body::Bytes, std::io::Error>>) -> Result<(String, u64), String> {
    use futures_util::StreamExt;
    let body = json!({"model": ep.1, "stream": true,
        "messages":[{"role":"system","content":sys},{"role":"user","content":user}],
        "max_tokens": 1600, "temperature": 0.3,
        "stream_options":{"include_usage":true}, "timings_per_token":true,
        "chat_template_kwargs":{"enable_thinking": true}, "reasoning_effort":"high"});
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(600)).build().map_err(|e| e.to_string())?;
    let mut req = cli.post(&ep.0).json(&body);
    if !ep.2.is_empty() { req = req.header("Authorization", format!("Bearer {}", ep.2)); }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() { return Err(format!("{}", resp.status())); }
    let mut stream = resp.bytes_stream();
    let mut buf = String::new();
    let mut content = String::new();
    let mut tokens = 0u64;
    while let Some(chunk) = stream.next().await {
        let Ok(b) = chunk else { break };
        buf.push_str(&String::from_utf8_lossy(&b));
        while let Some(pos) = buf.find('\n') {
            let line: String = buf.drain(..=pos).collect();
            let line = line.trim();
            let Some(d) = line.strip_prefix("data:") else { continue };
            let d = d.trim(); if d.is_empty() || d == "[DONE]" { continue; }
            let Ok(j) = serde_json::from_str::<Value>(d) else { continue };
            if let Some(u) = j["usage"]["completion_tokens"].as_u64() { tokens = u; }
            if let Some(r) = j["choices"][0]["delta"]["reasoning_content"].as_str() {
                if !r.is_empty() {
                    let ev = json!({"id": cid, "member": member, "object": "chat.completion.chunk", "created": unix_secs(), "model": nname,
                        "choices": [{"index": 0, "delta": {"reasoning_content": r}, "finish_reason": null}]});
                    let _ = tx.send(Ok(axum::body::Bytes::from(format!("data: {}\n\n", ev)))).await;
                }
            }
            if let Some(c) = j["choices"][0]["delta"]["content"].as_str() {
                if !c.is_empty() {
                    content.push_str(c);
                    if !forward_content { continue; }
                    let ev = json!({"id": cid, "member": member, "object": "chat.completion.chunk", "created": unix_secs(), "model": nname,
                        "choices": [{"index": 0, "delta": {"content": c}, "finish_reason": null}]});
                    let _ = tx.send(Ok(axum::body::Bytes::from(format!("data: {}\n\n", ev)))).await;
                }
            }
        }
    }
    if tokens == 0 { tokens = (content.chars().count() as f64 / 1.7).max(1.0) as u64; }
    Ok((content, tokens))
}

fn load_speed() -> HashMap<String, Value> {
    std::fs::read_to_string(paths::config("speed.json")).ok()
        .and_then(|t| serde_json::from_str::<HashMap<String, Value>>(&t).ok())
        .unwrap_or_default()
}

async fn record_speed(app: &Arc<App>, id: &str, dec: f64, pre: f64, ttft: Option<f64>) {
    if id.is_empty() { return; }
    let mut m = app.speed.lock().await;
    let old = m.get(id).cloned().unwrap_or(json!({}));
    m.insert(id.to_string(), json!({
        "dec": old["dec"].as_f64().unwrap_or(0.0),
        "pre": old["pre"].as_f64().unwrap_or(0.0),
        "ts": unix_secs(),
        "decode_tps": (dec * 10.0).round() / 10.0,
        "prefill_tps": (pre * 10.0).round() / 10.0,
        "ttft": ttft.map(|v| (v * 100.0).round() / 100.0),
        "ttft_ok": ttft.is_some(),
        "live": true
    }));
    if let Ok(t) = serde_json::to_string(&*m) { let _ = std::fs::write(paths::config("speed.json"), t); }
}

/// 有些模型的工具调用是文本格式（Qwen/Hermes 的 <tool_call> 块），这里兜底解析。
fn parse_xml_tool_calls(text: &str) -> Vec<Value> {
    let mut out = vec![];
    let mut rest = text;
    while let Some(start) = rest.find("<tool_call>") {
        let after = &rest[start + "<tool_call>".len()..];
        let Some(end) = after.find("</tool_call>") else { break };
        let block = &after[..end];
        let fname = block.split("<function=").nth(1).and_then(|s| s.split('>').next()).unwrap_or("").trim();
        let mut args = serde_json::Map::new();
        let mut b = block;
        while let Some(ps) = b.find("<parameter=") {
            let ap = &b[ps + "<parameter=".len()..];
            let Some(ne) = ap.find('>') else { break };
            let key = ap[..ne].trim();
            let vp = &ap[ne + 1..];
            let Some(ve) = vp.find("</parameter>") else { break };
            args.insert(key.to_string(), json!(vp[..ve].trim()));
            b = &vp[ve + "</parameter>".len()..];
        }
        out.push(json!({"id": format!("call_xml_{}", out.len()), "type": "function",
            "function": {"name": fname, "arguments": serde_json::to_string(&args).unwrap_or_else(|_| "{}".into())}}));
        rest = &after[end + "</tool_call>".len()..];
    }
    out
}
fn strip_xml_tool_calls(text: &str) -> String {
    let mut out = text.to_string();
    loop {
        let Some(a) = out.find("<tool_call>") else { break };
        let Some(b) = out[a..].find("</tool_call>") else { break };
        let end = a + b + "</tool_call>".len();
        out.replace_range(a..end, "");
    }
    out
}

/// 团队成员带工作区工具的回合：自动执行 fs_write/fs_read 等，最多 4 轮，真正把文件写进工作区。
async fn team_member_agent(app: &Arc<App>, ep: &(String, String, String), inst_id: &str, ws: &std::path::Path, system: &str, user: &str,
    tx: &tokio::sync::mpsc::Sender<Result<axum::body::Bytes, std::io::Error>>, cid: &str, member: &str, nname: &str, effort: &str, max_tokens: u64, thinking: bool) -> Result<(String, u64), String> {
    let tools = agent_tools("workspace", false);
    let mut msgs = vec![
        json!({"role": "system", "content": system}),
        json!({"role": "user", "content": user}),
    ];
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(900)).build().map_err(|e| e.to_string())?;
    let mut total: u64 = 0;
    for _ in 0..6 {
        let mut body = json!({"model": ep.1, "messages": msgs, "tools": tools, "tool_choice": "auto",
            "max_tokens": if max_tokens > 0 { max_tokens } else { 4096 }, "stream": false});
        if effort == "off" || (!thinking && (effort.is_empty() || effort == "auto")) {
            body["chat_template_kwargs"] = json!({"enable_thinking": false});
        } else {
            body["chat_template_kwargs"] = json!({"enable_thinking": true});
            body["reasoning_effort"] = json!(if effort.is_empty() || effort == "auto" { "medium" } else { effort });
        }
        let mut r = cli.post(&ep.0).json(&body);
        if !ep.2.is_empty() { r = r.header("Authorization", format!("Bearer {}", ep.2)); }
        let resp = r.send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() { return Err(format!("{}", resp.status())); }
        let v: Value = resp.json().await.map_err(|e| e.to_string())?;
        let tm = &v["timings"];
        let dec = tm["predicted_per_second"].as_f64().unwrap_or(0.0);
        let pre = tm["prompt_per_second"].as_f64().unwrap_or(0.0);
        let ttft = if dec > 0.0 {
            Some((tm["prompt_ms"].as_f64().unwrap_or(0.0) + tm["predicted_per_token_ms"].as_f64().unwrap_or(0.0)) / 1000.0)
        } else { None };
        record_speed(app, inst_id, dec, pre, ttft).await;
        total += v["usage"]["completion_tokens"].as_u64().unwrap_or(0);
        let mut msg = v["choices"][0]["message"].clone();
        let mut calls = msg["tool_calls"].as_array().cloned().unwrap_or_default();
        if calls.is_empty() {
            let raw = msg["content"].as_str().unwrap_or("").to_string();
            let xml = parse_xml_tool_calls(&raw);
            if !xml.is_empty() {
                calls = xml;
                let cleaned = strip_xml_tool_calls(&raw);
                msg["content"] = json!(cleaned);
                msg["tool_calls"] = json!(calls);
            } else {
                return Ok((save_code_blocks(&raw, ws), total));
            }
        }
        msgs.push(msg.clone());
        for c in calls.iter() {
            let name = c["function"]["name"].as_str().unwrap_or("");
            let args = serde_json::from_str::<Value>(c["function"]["arguments"].as_str().unwrap_or("{}"))
                .unwrap_or_else(|_| json!({}));
            let call_id = c["id"].as_str().unwrap_or("").to_string();
            let path_arg = args["path"].as_str().or_else(|| args["query"].as_str()).unwrap_or("");
            let arg_pv: String = path_arg.chars().take(160).collect();
            tx_json(tx, json!({"id": cid, "object": "chat.completion.chunk", "created": unix_secs(),
                "model": nname, "member": member,
                "moestrata_team": {"phase": "tool_start", "member": member, "tool": name, "args": arg_pv, "call_id": call_id}})).await;
            let out = agent_exec_in(app, "workspace", name, &args, ws).await;
            let ok = out.get("error").is_none();
            let summary = if let Some(e) = out["error"].as_str() {
                format!("失败：{e}")
            } else if name == "fs_write" {
                format!("写入 {} 字节", out["bytes"].as_u64().unwrap_or(0))
            } else if name == "fs_read" {
                format!("读取 {} 字节", out["bytes"].as_u64().unwrap_or(0))
            } else if name == "fs_list" {
                format!("列出 {} 项", out["count"].as_u64().unwrap_or(0))
            } else { "完成".to_string() };
            tx_json(tx, json!({"id": cid, "object": "chat.completion.chunk", "created": unix_secs(),
                "model": nname, "member": member,
                "moestrata_team": {"phase": "tool", "member": member, "tool": name, "args": arg_pv, "summary": summary, "ok": ok, "call_id": call_id}})).await;
            msgs.push(json!({"role": "tool", "tool_call_id": c["id"], "content": out.to_string()}));
        }
    }
    Ok((String::new(), total))
}

/// 把回复里的大代码块自动落盘到工作区，返回替换成文件名的文本。
fn save_code_blocks(text: &str, ws: &std::path::Path) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut n = 0usize;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if let Some(lang) = t.strip_prefix("```") {
            let lang = lang.trim().to_lowercase();
            if !lang.is_empty() {
                if let Some(j) = (i + 1..lines.len()).find(|&j| lines[j].trim() == "```") {
                    let body = lines[i + 1..j].join("\n");
                    if body.chars().count() > 200 {
                        let ext = match lang.as_str() {
                            "html" => "html", "svg" => "svg", "python" | "py" => "py",
                            "javascript" | "js" => "js", "typescript" | "ts" => "ts",
                            "css" => "css", "json" => "json", "markdown" | "md" => "md",
                            _ => "txt",
                        };
                        let _ = std::fs::create_dir_all(ws);
                        let name = format!("团队产出-{}-{}.{}", unix_secs(), n, ext);
                        if std::fs::write(ws.join(&name), &body).is_ok() {
                            out.push_str(&format!("\n已生成文件：`{}`（工作区）\n", name));
                            n += 1;
                            i = j + 1;
                            continue;
                        }
                    }
                }
            }
        }
        out.push_str(lines[i]);
        out.push('\n');
        i += 1;
    }
    out
}

/// 从文本里抠出 HTML（围栏或裸 <!DOCTYPE>/<html>），用于兜底落盘。
fn grab_html(text: &str) -> Option<String> {
    if let Some(i) = text.find("```html") {
        let after = &text[i + 7..];
        if let Some(j) = after.find("```") {
            let body = after[..j].trim();
            if body.chars().count() > 200 { return Some(body.to_string()); }
        }
    }
    for tag in ["<!DOCTYPE", "<!doctype", "<html"] {
        if let Some(i) = text.find(tag) {
            let after = &text[i..];
            if let Some(j) = after.rfind("</html>") {
                return Some(after[..j + 7].to_string());
            }
        }
    }
    None
}
fn find_html_names(text: &str) -> Vec<String> {
    let mut out = vec![];
    for raw in text.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '/')) {
        let t = raw.trim();
        if t.ends_with(".html") && !t.contains("://") {
            let name = t.rsplit('/').next().unwrap_or(t);
            if !name.is_empty() && !out.contains(&name.to_string()) { out.push(name.to_string()); }
        }
    }
    out
}
fn save_fallback_html(ws: &std::path::Path, texts: &[String]) -> Option<String> {
    for t in texts {
        if let Some(h) = grab_html(t) {
            let _ = std::fs::create_dir_all(ws);
            let name = format!("团队产出-{}.html", unix_secs());
            if std::fs::write(ws.join(&name), h).is_ok() { return Some(name); }
        }
    }
    None
}

fn team_history(msgs: &[Value], max_chars: usize) -> String {
    let mut out = String::new();
    for m in msgs.iter().rev().take(12).rev() {
        let role = m["role"].as_str().unwrap_or("");
        if role != "user" && role != "assistant" { continue; }
        let txt = msg_text(&m["content"]);
        if txt.trim().is_empty() { continue; }
        let t: String = txt.chars().take(700).collect();
        out.push_str(if role == "user" { "用户：" } else { "助手：" });
        out.push_str(&t);
        out.push('\n');
    }
    let n = out.chars().count();
    if n > max_chars { out.chars().skip(n - max_chars).collect() } else { out }
}

fn strip_team_heading(text: &str, user_line: &str) -> String {
    let s = text.lines()
        .filter(|l| { let t = l.trim_start_matches('#').trim(); !(l.trim_start().starts_with('#') && t == "直接回答") })
        .collect::<Vec<_>>().join("\n").trim().to_string();
    let mut ls = s.lines();
    if let Some(first) = ls.next() {
        let h = first.trim_start_matches('#').trim();
        if first.trim_start().starts_with('#') && ((!user_line.is_empty() && h.contains(user_line)) || h.contains("直接回答")) {
            return ls.collect::<Vec<_>>().join("\n").trim().to_string();
        }
    }
    s
}

async fn team_run(app: Arc<App>, team: Value, user: String, msgs: Vec<Value>, req_stream: bool, show_team: bool,
                  tx: tokio::sync::mpsc::Sender<Result<axum::body::Bytes, std::io::Error>>) -> Result<String, String> {
    use futures_util::stream::FuturesUnordered;
    use futures_util::StreamExt;
    let t0 = std::time::Instant::now();
    let tid0 = team["id"].as_str().unwrap_or("").to_string();
    let ws_base = workspace_dir(&team_ws_of(&tid0));
    let members = team["members"].as_array().cloned().unwrap_or_default();
    let (nid, nname) = (team["id"].as_str().unwrap_or(""), team["name"].as_str().unwrap_or("团队"));
    let cid = format!("chatcmpl-team-{}", unix_secs());
    let env = |delta: Value, finish: Value| json!({
        "id": cid, "object": "chat.completion.chunk", "created": unix_secs(), "model": nname,
        "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]
    });
    let reason = |s: String| env(json!({"reasoning_content": s}), json!(null));
    let role = |r: &str| members.iter().find(|m| team_has_role(m, r));
    let planner = members.iter().find(|m| m["leader"].as_bool().unwrap_or(false)).cloned()
        .or_else(|| role("planner").cloned())
        .or_else(|| members.first().cloned())
        .ok_or("团队没有成员")?;
    let verifier = role("verifier").cloned().unwrap_or_else(|| planner.clone());
    let wroles = ["worker","nsfw","research","coding","summarizer"];
    let workers: Vec<Value> = members.iter().filter(|m| wroles.iter().any(|r| team_has_role(m, r))).cloned().collect();
    let pep = team_ep(&app, &planner).await?;
    let smalltalk = user.chars().count() <= 15 || ["你好","您好","hi","hello","在吗"].iter().any(|x| user.trim().eq_ignore_ascii_case(x));
    let mut total_tokens: u64 = 0;
    let mut tasks: Vec<Value> = vec![];
    if !smalltalk {
        let pn = planner["name"].as_str().unwrap_or("规划者");
        let pn = planner["name"].as_str().unwrap_or("规划者");
        let total_w: u64 = members.iter().map(|m| m["weight"].as_u64().unwrap_or(50).max(1)).sum::<u64>().max(1);
        let roster = members.iter().map(|m| {
            let nm = m["name"].as_str().unwrap_or("成员");
            let rs = m["roles"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("/")).unwrap_or_default();
            let mode = match m["mode"].as_str().unwrap_or("both") { "think" => "偏思考", "execute" => "偏执行", _ => "思考+执行" };
            let wt = m["weight"].as_u64().unwrap_or(50);
            let pct = (wt * 100 / total_w).max(1);
            let mut tags = m["tags"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect::<Vec<_>>()).unwrap_or_default();
            if tags.is_empty() {
                let mine = m["roles"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect::<Vec<_>>()).unwrap_or_default();
                for r in mine {
                    if members.iter().any(|o| !std::ptr::eq(o, m) && o["roles"].as_array().map(|a| a.iter().any(|x| x.as_str() == Some(r.as_str()))).unwrap_or(false)) {
                        tags.push(r);
                    }
                }
                tags.dedup();
            }
            let tags = tags.join("、");
            let lead = if m["leader"].as_bool().unwrap_or(false) { "【领导】" } else { "" };
            format!("- {nm}{lead}：{rs}；{mode}；分工占比 {pct}%；标签 {tags}")
        }).collect::<Vec<_>>().join("
");
        let ctx = team_history(&msgs, 2200);
        let plan_sys = format!("你叫 {}，是 AI 智能体团队的规划者（领导）。团队成员如下：\n{}\n\n最近的会话上下文：\n{}\n\n把用户任务拆成 2-4 个可并行子任务，尽量让每个成员至少承担一个，并按分工占比分配，可指定成员；只输出 JSON：{{\"tasks\":[{{\"title\":\"\",\"prompt\":\"\",\"member\":\"可选，成员名字\"}}]}}。不要输出别的。", pn, roster, ctx);
        tx_json(&tx, json!({"id": cid, "object": "chat.completion.chunk", "created": unix_secs(), "model": nname, "member": pn,
            "moestrata_team": {"phase": "member_start", "member": pn, "title": "规划拆解"}})).await;
        let plan_raw = match team_verifier_stream(&pep, &cid, nname, pn, &plan_sys, &user, false, &tx).await {
            Ok((t, tok)) => { total_tokens += tok; Some(t) }
            Err(_) => team_call(&pep, &plan_sys, &user, 800).await.ok().map(|(t, tok, _, r)| {
                total_tokens += tok;
                if !r.trim().is_empty() { format!("{}\n{}", t, r) } else { t }
            }),
        };
        if let Some(t) = plan_raw {
            tasks = serde_json::from_str::<Value>(&t).ok().and_then(|v| v["tasks"].as_array().cloned()).unwrap_or_default();
            tasks.truncate(4);
        }
    }
    if tasks.is_empty() {
        let ft: String = user.lines().next().unwrap_or("").trim().chars().take(18).collect();
        let ft = if ft.is_empty() { "完成用户任务".to_string() } else { ft };
        tasks.push(json!({"title": ft, "prompt": user}));
    }
    let mut workers = workers;
    if workers.is_empty() { workers = vec![planner.clone()]; }
    if show_team {
        let graph: Vec<Value> = tasks.iter().enumerate().map(|(i,t)| {
            let w = workers.get(i % workers.len()).cloned().unwrap_or(planner.clone());
            json!({"title": t["title"], "worker": w["name"], "source": w["source"]})
        }).collect();
        tx_json(&tx, json!({"moestrata_team":{"phase":"graph","tasks":graph}})).await;
    }
    let ctx_all = team_history(&msgs, 1800);
    let mut futs = FuturesUnordered::new();
    fn weighted_worker(workers: &[Value], idx: usize) -> Value {
        let mut pool: Vec<Value> = vec![];
        for w in workers {
            let wt = w["weight"].as_u64().unwrap_or(50).max(5);
            for _ in 0..((wt / 10).max(1)) { pool.push(w.clone()); }
        }
        if pool.is_empty() { return workers[0].clone(); }
        pool[idx % pool.len()].clone()
    }
    for (i, task) in tasks.iter().enumerate() {
        let by_name = task["member"].as_str()
            .and_then(|n| workers.iter().find(|w| w["name"].as_str() == Some(n)).cloned());
        let m = by_name.unwrap_or_else(|| weighted_worker(&workers, i));
        let app2 = app.clone();
        let prompt = task["prompt"].as_str().unwrap_or(&user).to_string();
        let title = task["title"].as_str().unwrap_or("子任务").to_string();
        let tx2 = tx.clone(); let cid2 = cid.clone(); let name2 = nname.to_string();
        let ctx2 = ctx_all.clone(); let user2 = user.clone(); let wsb = ws_base.clone();
        futs.push(async move {
            let ep = team_ep(&app2, &m).await?;
            let wn = m["name"].as_str().unwrap_or("成员");
            let wsys = format!("你叫 {}，是团队成员，只完成分配给你的子任务；共享工作区：{}。\n用户当前任务：{}\n最近会话上下文：\n{}\n需要交付文件时必须实际调用 fs_write 在工作区创建（相对路径会落到工作区）；只回复文字而不调用 fs_write 会被判失败，不要贴代码；完成后用一两句话汇报。", wn, wsb.display(), user2, ctx2);
            tx_json(&tx2, json!({"id": cid2, "object": "chat.completion.chunk", "created": unix_secs(),
                "model": name2, "member": wn,
                "moestrata_team": {"phase": "member_start", "member": wn, "title": title}})).await;
            let iid = m["source"].as_str().and_then(|x| x.strip_prefix("local:")).unwrap_or("").to_string();
            let meff = m["effort"].as_str().unwrap_or("auto").to_string();
            let (mmax, mthink) = {
                let list = app2.instances.lock().await;
                match list.iter().find(|x| x.id == iid) {
                    Some(x) => (x.max_tokens as u64, x.thinking),
                    None => (4096, true),
                }
            };
            let (text, tok) = match team_member_agent(&app2, &ep, &iid, &wsb, &wsys, &prompt, &tx2, &cid2, wn, &name2, &meff, mmax, mthink).await {
                Ok(v) => v,
                Err(_) => {
                    let (t, k) = team_verifier_stream(&ep, &cid2, &name2, wn, &wsys, &prompt, true, &tx2).await?;
                    (save_code_blocks(&t, &wsb), k)
                },
            };
            Ok::<_, String>((title, text, tok))
        });
    }
    let mut texts: Vec<String> = vec![];
    while let Some(r) = futs.next().await {
        match r {
            Ok((title, text, tok)) => {
                total_tokens += tok;
                if show_team { tx_json(&tx, json!({"moestrata_team":{"phase":"node_done","title":title,"chars":text.chars().count()}})).await; }
                texts.push(format!("## {title}\n{text}"));
            }
            Err(_) => {}
        }
    }
    if texts.is_empty() { return Err("所有成员都失败了（实例是否在线？）".into()); }
    let fallback_file = save_fallback_html(&ws_base, &texts);
    let mut merged = texts.join("\n\n");
    if let Some(f) = &fallback_file { merged.push_str(&format!("\n\n[系统] 已实际生成文件：`{}`（工作区）", f)); }
    let vep = team_ep(&app, &verifier).await.unwrap_or(pep.clone());
    let vn = verifier["name"].as_str().unwrap_or("校验者");
    let vsys = format!("你叫 {}，是团队的校验者/主编。合并成员结果，去重、消矛盾，直接输出中文最终答案；不要提内部流程。代码不要贴在回答里：需要交付文件时给出工作区里的文件名即可。", vn);
    let vctx = team_history(&msgs, 1600);
    let vuser = format!("用户任务：\n{user}\n\n最近会话上下文：\n{vctx}\n\n成员结果：\n{merged}");
    tx_json(&tx, json!({"id": cid, "object": "chat.completion.chunk", "created": unix_secs(), "model": nname, "member": vn,
        "moestrata_team": {"phase": "member_start", "member": vn, "title": "校验合并"}})).await;
    let (mut final_text, vtok, _, _) = team_call(&vep, &vsys, &vuser, 2048).await
        .unwrap_or((merged.clone(), 0, 0.0, String::new()));
    total_tokens += vtok;
    // 去掉“## 直接回答”这类占位标题；内容为空时让校验者重新完整回答
    let fu = user.lines().next().unwrap_or("").trim().to_string();
    final_text = strip_team_heading(&final_text, &fu);
    if final_text.chars().count() < 8 {
        let repair = "请直接完成用户任务，输出完整、可用的中文结果；不要只写“直接回答”或标题占位。";
        if let Ok((t, tk, _, _)) = team_call(&vep, repair, &user, 2048).await {
            total_tokens += tk;
            let t2 = strip_team_heading(&t, &fu);
            if t2.chars().count() >= 8 { final_text = t2; }
        }
    }
    if final_text.trim().is_empty() {
        let m2 = strip_team_heading(&merged, &fu);
        final_text = if m2.chars().count() >= 4 { m2 } else {
            "团队这次没有返回有效内容，请重新发送一次；如果持续出现，检查模型是否在线或报错。".to_string()
        };
    }
    final_text = save_code_blocks(&final_text, &ws_base);
    if let Some(f) = &fallback_file {
        let claimed = find_html_names(&final_text);
        let mut fixed = false;
        for c in claimed.iter() {
            let p = ws_base.join(c);
            if !p.exists() && !c.contains("..") {
                if std::fs::copy(ws_base.join(f), &p).is_ok() { fixed = true; break; }
            } else if p.exists() { fixed = true; break; }
        }
        if !fixed { final_text.push_str(&format!("\n\n已生成文件：`{}`（工作区）", f)); }
    }
    // 最后兜底：用户要 HTML 但工作区确实没有文件时，让校验者直接产出完整 HTML 并落盘
    let mut actual = fallback_file.clone().filter(|f| ws_base.join(f).exists());
    if actual.is_none() {
        for c in find_html_names(&final_text) { if ws_base.join(&c).exists() { actual = Some(c); break; } }
    }
    if actual.is_none() {
        if let Ok(rd) = std::fs::read_dir(&ws_base) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("html")).unwrap_or(false) {
                    let recent = e.metadata().ok().and_then(|m| m.modified().ok())
                        .and_then(|t| t.elapsed().ok()).map(|d| d.as_secs() < 600).unwrap_or(false);
                    if recent { actual = p.file_name().map(|x| x.to_string_lossy().to_string()); break; }
                }
            }
        }
    }
    if actual.is_none() && user.to_lowercase().contains("html") {
        let repair_sys = "你是前端工程师。只输出一个完整、可直接运行的 HTML 文档，从 <!DOCTYPE html> 开始到 </html> 结束；不要解释，不要 Markdown 代码围栏。";
        if let Ok((code, tk, _, _)) = team_call(&vep, repair_sys, &user, 4096).await {
            total_tokens += tk;
            if let Some(h) = grab_html(&code) {
                let name = find_html_names(&final_text).first().cloned()
                    .unwrap_or_else(|| format!("团队产出-{}.html", unix_secs()));
                if !name.contains("..") && std::fs::write(ws_base.join(&name), h).is_ok() {
                    actual = Some(name.clone());
                    if !final_text.contains(&name) { final_text.push_str(&format!("\n\n已生成文件：`{}`（工作区）", name)); }
                }
            }
        }
    }
    let wall = t0.elapsed().as_secs_f64().max(0.05);
    for chunk in final_text.chars().collect::<Vec<_>>().chunks(120) {
        let s: String = chunk.iter().collect();
        tx_json(&tx, env(json!({"content": s}), json!(null))).await;
    }
    tx_json(&tx, json!({"moestrata_stats":{"team":true,"name":nname,"ttft":0.0,
        "prompt_tokens":0,"completion_tokens":total_tokens,"predicted_n":total_tokens,
        "predicted_ms":wall*1000.0,"predicted_per_second": if wall>0.0 { total_tokens as f64/wall } else {0.0},"cache_n":0}})).await;
    tx_json(&tx, env(json!({}), json!("stop"))).await;
    tx_json(&tx, json!({"id": cid, "object": "chat.completion.chunk", "model": nname, "choices": [],
        "usage": {"prompt_tokens":0,"completion_tokens":total_tokens,"total_tokens":total_tokens}})).await;
    let _ = req_stream;
    Ok(final_text)
}
/// 团队里承担工具调用的成员优先级：编码/执行类在前，规划/校验在后。
fn team_tool_members(team: &Value) -> Vec<Value> {
    let members = team["members"].as_array().cloned().unwrap_or_default();
    let prefer = ["coding", "worker", "research", "summarizer", "planner", "verifier", "vision", "nsfw", "router"];
    let mut out: Vec<Value> = Vec::new();
    let dup = |out: &Vec<Value>, m: &Value| out.iter().any(|x| x["source"] == m["source"] && x["name"] == m["name"]);
    for r in prefer {
        for m in &members {
            if !team_has_role(m, r) || dup(&out, m) { continue; }
            out.push(m.clone());
        }
    }
    for m in &members {
        if !dup(&out, m) { out.push(m.clone()); }
    }
    out
}

/// 带 tools 的团队请求：成员按顺序在同一个“群聊”里发言，后发言者能看到本轮
/// 前面成员说过的话；工具结果由客户端在下一轮完整带回，所以所有成员共享同一段
/// 上下文（包括别人读到的文件内容）。谁先给出 tool_calls，谁说完后本轮即结束，
/// 调用交回客户端执行；等待期间持续发 keepalive，避免客户端判定流停住而重试。
async fn team_tool_round(app: Arc<App>, team: Value, body: Value) -> Response {
    let stream = body["stream"].as_bool().unwrap_or(false);
    let tname = team["name"].as_str().unwrap_or("团队").to_string();
    let msgs_in = body["messages"].as_array().cloned().unwrap_or_default();
    let all = team_tool_members(&team);
    if all.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "团队没有成员"}))).into_response();
    }
    let mut execs: Vec<Value> = all.iter()
        .filter(|m| m["mode"].as_str() != Some("think"))
        .filter(|m| ["coding", "worker", "research", "summarizer"].iter().any(|r| team_has_role(m, r)))
        .cloned().collect();
    if execs.is_empty() {
        execs = all.iter().filter(|m| m["mode"].as_str() != Some("think")).cloned().collect();
    }
    if execs.is_empty() { execs = all.clone(); }
    execs.sort_by_key(|m| -(m["weight"].as_i64().unwrap_or(50)));
    execs.truncate(3);
    // 轮换首发成员，避免每次都是同一个人抢到工具调用
    let round_no = msgs_in.iter()
        .filter(|m| m["role"].as_str() == Some("assistant") && m.get("tool_calls").map(|t| t.is_array()).unwrap_or(false))
        .count();
    let n = execs.len();
    let start_i = if n > 0 { round_no % n } else { 0 };
    let ordered: Vec<Value> = (0..n).map(|i| execs[(start_i + i) % n].clone()).collect();
    let tid = team["id"].as_str().unwrap_or("").to_string();
    let skey = conv_key(&body);
    let mut title = String::new();
    for m in msgs_in.iter() {
        if m["role"].as_str() != Some("user") { continue; }
        let c = clean_user_text(&msg_text(&m["content"]));
        if c.chars().count() >= 2 && !looks_meta_title(&c) { title = c; break; }
    }
    if title.is_empty() {
        title = msgs_in.iter().rev().filter(|m| m["role"] == "user")
            .map(|m| clean_user_text(&msg_text(&m["content"]))).find(|t| !t.is_empty() && !looks_meta_title(t))
            .unwrap_or_else(|| "外部团队会话".to_string());
    }
    let mut ws = team_ws_of(&tid);
    if let Some(cwd) = cwd_of(&msgs_in) {
        if let Some(n) = ensure_ws_for_cwd(&cwd) {
            if n != ws { save_team_ws(&tid, &n); ws = n; }
        }
    }
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(512);
    let app2 = app.clone();
    let tn = tname.clone();
    tokio::spawn(async move {
        team_round_run(app2, tn, tid, skey, title, ws, body, ordered, msgs_in, tx).await;
    });
    if stream {
        let resp_body = axum::body::Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(rx));
        return Response::builder().status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
            .header(header::CACHE_CONTROL, "no-cache").body(resp_body)
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }
    // 非流式：把同一套群聊事件收拢成一个 JSON 响应
    let mut content = String::new();
    let mut calls: Vec<Value> = vec![];
    let mut finish = "stop".to_string();
    while let Some(Ok(b)) = rx.recv().await {
        let line = String::from_utf8_lossy(&b).to_string();
        for part in line.split("\n\n") {
            let p = part.trim();
            let Some(d) = p.strip_prefix("data:") else { continue };
            let d = d.trim();
            if d.is_empty() || d == "[DONE]" { continue; }
            let Ok(j) = serde_json::from_str::<Value>(d) else { continue };
            if let Some(f) = j["choices"][0]["finish_reason"].as_str() { finish = f.to_string(); }
            if let Some(c) = j["choices"][0]["delta"]["content"].as_str() { content.push_str(c); }
            if let Some(tcs) = j["choices"][0]["delta"]["tool_calls"].as_array() {
                for t in tcs { calls.push(t.clone()); }
            }
        }
    }
    let msg = if calls.is_empty() {
        json!({"role": "assistant", "content": content})
    } else {
        json!({"role": "assistant", "content": if content.is_empty() { Value::Null } else { json!(content) }, "tool_calls": calls})
    };
    Json(json!({"id": format!("chatcmpl-team-{}", unix_secs()), "object": "chat.completion", "model": tname,
        "choices": [{"index": 0, "message": msg, "finish_reason": finish}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0, "total_tokens": 0}})).into_response()
}

async fn team_round_run(app: Arc<App>, tname: String, tid: String, skey: String, title: String, ws: String,
                        body: Value, execs: Vec<Value>, msgs_in: Vec<Value>,
                        tx: tokio::sync::mpsc::Sender<Result<axum::body::Bytes, std::io::Error>>) {
    use futures_util::stream::StreamExt;
    let cid = format!("chatcmpl-team-{}", unix_secs());
    let env = |delta: Value, finish: Value| json!({
        "id": cid, "object": "chat.completion.chunk", "created": unix_secs(), "model": tname,
        "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]
    });
    tx_json(&tx, env(json!({"role": "assistant", "content": ""}), json!(null))).await;
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(1800)).build().unwrap();
    let mut room: Vec<(String, String)> = vec![];
    let mut sess_msgs: Vec<Value> = vec![];
    let mut lazy_ensured = false;
    let mut emitted = false;
    for m in execs.iter() {
        let name = m["name"].as_str().unwrap_or("成员").to_string();
        let m2 = m.clone();
        let Ok(ep) = team_ep(&app, &m2).await else {
            live_emit(json!({"kind": "member_offline", "team_id": tid, "member": name}));
            continue;
        };
        if !lazy_ensured {
            lazy_ensured = true;
            sessions::ensure(&skey, &title, &format!("team:{tid}"), &ws);
            live_emit(json!({"kind": "session", "team": tname, "team_id": tid, "session": skey, "title": title, "ws": ws, "source": "v1"}));
        }
        live_emit(json!({"kind": "member_start", "team_id": tid, "session": skey, "member": name}));
        live_emit(json!({"kind": "graph", "team_id": tid, "session": skey,
            "tasks": [{"title": "协作中", "worker": name, "done": false}]}));
        let ws_path = workspace_dir(&ws);
        let ws_files: Vec<String> = std::fs::read_dir(&ws_path).ok().map(|rd| rd.flatten().take(40)
            .map(|e| { let d = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                if d { format!("{}/", e.file_name().to_string_lossy()) } else { e.file_name().to_string_lossy().to_string() } })
            .collect()).unwrap_or_default();
        let mut sys = format!("你是 AI 智能体团队成员「{name}」。你们在同一个群聊里协作：会话历史里的 tool 消息是同事调用工具得到的结果，可以直接引用和继续处理。共享工作区：{}；现有文件：{}。读写文件优先用这里的绝对路径，历史会话记录保存在 MoeStrata 会话库（同一工作区）。",
            ws_path.display(), if ws_files.is_empty() { "（空）".to_string() } else { ws_files.join("、") });
        if !room.is_empty() {
            sys.push_str("\n本轮同事已经说过的话：\n");
            for (n2, c2) in room.iter().rev().take(6).rev() {
                let c2: String = c2.chars().take(1200).collect();
                sys.push_str(&format!("【{n2}】{c2}\n"));
            }
            sys.push_str("请接着同事的话说：可补充、纠错或继续调用工具，不要重复已经说过的内容。");
        } else {
            sys.push_str("直接用中文给出结论；需要时主动调用工具，不要只描述步骤。");
        }
        let mut msgs2: Vec<Value> = vec![json!({"role": "system", "content": sys})];
        msgs2.extend(msgs_in.clone());
        let mut b = body.clone();
        if let Some(o) = b.as_object_mut() {
            o.remove("stream_options");
            o.insert("stream".into(), json!(true));
            o.insert("messages".into(), json!(msgs2));
            o.insert("model".into(), json!(ep.1));
        }
        let mut rq = cli.post(&ep.0).json(&b);
        if !ep.2.is_empty() { rq = rq.header("Authorization", format!("Bearer {}", ep.2)); }
        let mut fut = Box::pin(rq.send());
        let mut tick = tokio::time::interval(Duration::from_secs(5));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let resp = loop {
            tokio::select! {
                _ = tick.tick() => {
                    if tx.send(Ok(axum::body::Bytes::from_static(b": keepalive\n\n"))).await.is_err() { return; }
                }
                r = &mut fut => break r,
            }
        };
        let Ok(resp) = resp else { continue };
        if !resp.status().is_success() { let _ = resp.text().await; continue; }
        let mut up = resp.bytes_stream();
        let mut buf = String::new();
        let mut text = String::new();
        let mut calls: Vec<Value> = vec![];
        let mut started = false;
        let mut rstarted = false;
        while let Some(chunk) = up.next().await {
            let Ok(bytes) = chunk else { break };
            buf.push_str(&String::from_utf8_lossy(&bytes));
            while let Some(pos) = buf.find('\n') {
                let line: String = buf.drain(..=pos).collect();
                let line = line.trim();
                let Some(d) = line.strip_prefix("data:") else { continue };
                let d = d.trim();
                if d.is_empty() || d == "[DONE]" { continue; }
                let Ok(j) = serde_json::from_str::<Value>(d) else { continue };
                let delta = &j["choices"][0]["delta"];
                if let Some(r) = delta["reasoning_content"].as_str() {
                    if !r.is_empty() {
                        if !rstarted {
                            rstarted = true;
                            let pre = if emitted { format!("\n\n【{name}】思考：") } else { format!("【{name}】思考：") };
                            emitted = true;
                            tx_json(&tx, env(json!({"reasoning_content": pre}), json!(null))).await;
                        }
                        tx_json(&tx, env(json!({"reasoning_content": r}), json!(null))).await;
                    }
                }
                if let Some(c) = delta["content"].as_str() {
                    if !c.is_empty() {
                        if !started {
                            started = true;
                            let pre = if emitted { format!("\n\n【{name}】") } else { format!("【{name}】") };
                            emitted = true;
                            tx_json(&tx, env(json!({"content": pre}), json!(null))).await;
                        }
                        text.push_str(c);
                        tx_json(&tx, env(json!({"content": c}), json!(null))).await;
                        live_emit(json!({"kind": "delta", "team_id": tid, "session": skey, "member": name, "text": c}));
                    }
                }
                if let Some(tcs) = delta["tool_calls"].as_array() {
                    for tc in tcs {
                        let idx = tc["index"].as_u64().unwrap_or(0) as usize;
                        while calls.len() <= idx { calls.push(json!({"id": "", "name": "", "args": ""})); }
                        let slot = &mut calls[idx];
                        if let Some(id) = tc["id"].as_str() {
                            if !id.is_empty() { slot["id"] = json!(id); }
                        }
                        if let Some(nm) = tc["function"]["name"].as_str() {
                            if !nm.is_empty() { slot["name"] = json!(nm); }
                        }
                        if let Some(a) = tc["function"]["arguments"].as_str() {
                            let cur = slot["args"].as_str().unwrap_or("").to_string();
                            slot["args"] = json!(format!("{cur}{a}"));
                        }
                    }
                }
            }
        }
        if !calls.is_empty() {
            let mut out: Vec<Value> = vec![];
            for c in calls.iter() {
                if c["name"].as_str().unwrap_or("").is_empty() { continue; }
                let i = out.len();
                out.push(json!({"index": i,
                    "id": format!("call_{}_{}", i, unix_secs() % 1_000_000),
                    "type": "function",
                    "function": {"name": c["name"], "arguments": c["args"]}}));
            }
            if !out.is_empty() {
                if !started {
                    let pre = if emitted { format!("\n\n【{name}】") } else { format!("【{name}】") };
                    emitted = true;
                    tx_json(&tx, env(json!({"content": pre}), json!(null))).await;
                }
                live_emit(json!({"kind": "tool", "team_id": tid, "session": skey, "member": name, "calls": out.clone()}));
                let tool_txt = out.iter().map(|c| c["function"]["name"].as_str().unwrap_or("")).collect::<Vec<_>>().join(", ");
                sess_msgs.push(json!({"role": "tool", "kind": "tool", "name": name, "content": format!("调用工具：{tool_txt}")}));
                let names = out.iter().map(|c| c["function"]["name"].as_str().unwrap_or("")).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
                if !names.is_empty() {
                    let pre = if emitted { format!("\n\n🔧 {name} 调用工具：{names}\n") } else { format!("🔧 {name} 调用工具：{names}\n") };
                    emitted = true;
                    tx_json(&tx, env(json!({"content": pre}), json!(null))).await;
                }
                for tc in out { tx_json(&tx, env(json!({"tool_calls": [tc]}), json!(null))).await; }
                tx_json(&tx, env(json!({}), json!("tool_calls"))).await;
                sessions::append(&skey, &sess_msgs);
                live_emit(json!({"kind": "done", "team_id": tid, "session": skey}));
                let _ = tx.send(Ok(axum::body::Bytes::from("data: [DONE]\n\n"))).await;
                return;
            }
        }
        if !text.trim().is_empty() {
            room.push((name.clone(), text.clone()));
            sess_msgs.push(json!({"role": "assistant", "kind": "content", "name": name, "content": text}));
        }
        live_emit(json!({"kind": "member_done", "team_id": tid, "member": name}));
    }
    if !emitted {
        tx_json(&tx, env(json!({"content": "（团队当前没有可用成员，请检查实例是否已拉起。）"}), json!(null))).await;
    }
    sessions::append(&skey, &sess_msgs);
    live_emit(json!({"kind": "done", "team_id": tid, "session": skey}));
    tx_json(&tx, env(json!({}), json!("stop"))).await;
    let _ = tx.send(Ok(axum::body::Bytes::from("data: [DONE]\n\n"))).await;
}

async fn chat_team(app: Arc<App>, team: Value, req: &ChatReq, show_team: bool) -> Response {
    let user_all = req.messages.iter().filter(|m| m["role"] == "user")
        .map(|m| msg_text(&m["content"])).filter(|t| !t.trim().is_empty()).collect::<Vec<_>>();
    let user = user_all.join("\n\n");
    let _ = std::fs::write("/tmp/moestrata-team-last.json", json!({"messages": req.messages, "user": user}).to_string());
    if user.is_empty() { return (StatusCode::BAD_REQUEST, "团队请求缺 user").into_response(); }
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(64);
    let app2 = app.clone(); let team2 = team.clone();
    let msgs = req.messages.clone();
    tokio::spawn(async move {
        if let Err(e) = team_run(app2, team2, user, msgs, true, show_team, tx.clone()).await {
            tx_json(&tx, json!({"error": e})).await;
        }
        let _ = tx.send(Ok(axum::body::Bytes::from("data: [DONE]\n\n"))).await;
    });
    if req.stream {
        let body = axum::body::Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(rx));
        return Response::builder().status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
            .header(header::CACHE_CONTROL, "no-cache").body(body)
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }
    // 非流式：收集正文
    let mut content = String::new();
    let mut rx = rx;
    while let Some(Ok(b)) = rx.recv().await {
        let line = String::from_utf8_lossy(&b).to_string();
        for part in line.split("\n\n") {
            if let Some(d) = part.trim().strip_prefix("data:") {
                if let Ok(j) = serde_json::from_str::<Value>(d.trim()) {
                    if let Some(c) = j["choices"][0]["delta"]["content"].as_str() { content.push_str(c); }
                }
            }
        }
    }
    Json(json!({"id":"team","object":"chat.completion","model":team["name"],"choices":[{"index":0,"message":{"role":"assistant","content":content},"finish_reason":"stop"}],"usage":{"prompt_tokens":0,"completion_tokens":0,"total_tokens":0}})).into_response()
}

async fn api_v1_models(State(app): State<Arc<App>>) -> Json<Value> {
    let list = app.instances.lock().await.clone();
    let mut data = vec![];
    for m in list.into_iter() {
        let alive = if m.url.is_empty() { false } else {
            let h = health_of(&m.url).await;
            h["status"] == "ok" || h.get("loaded").and_then(|v| v.as_bool()).unwrap_or(false)
        };
        data.push(json!({"id": m.id, "object": "model", "owned_by": "moestrata",
                         "name": m.name, "engine": m.engine, "alive": alive, "port": m.port}));
    }
    let insts = app.instances.lock().await.clone();
    let clouds = load_cloud();
    for t in load_teams() {
        let tname = t["name"].as_str().unwrap_or("团队").to_string();
        let mut ctx: u64 = 0;
        for m in t["members"].as_array().cloned().unwrap_or_default() {
            let src = m["source"].as_str().unwrap_or("");
            if let Some(id) = src.strip_prefix("local:") {
                if let Some(i) = insts.iter().find(|x| x.id == id) { ctx = ctx.max(i.ctx as u64); }
            } else if let Some(id) = src.strip_prefix("cloud:") {
                if let Some(c) = clouds.iter().find(|x| x.id == id) {
                    let model = m["model"].as_str().filter(|x| !x.is_empty()).unwrap_or(&c.model);
                    if let Some(v) = c.models.get(model).and_then(|p| p["ctx"].as_u64()) { ctx = ctx.max(v); }
                }
            }
        }
        data.push(json!({"id": tname, "object": "model", "owned_by": "moestrata-team",
            "name": t["name"], "team": true, "team_id": t["id"], "context_length": ctx}));
    }
    Json(json!({"object": "list", "data": data}))
}

async fn api_v1_chat(State(app): State<Arc<App>>, headers: HeaderMap, Json(mut body): Json<Value>) -> Response {
    let wanted = body["model"].as_str().unwrap_or("").to_string();
    let team_hit = if let Some(tid) = wanted.strip_prefix("team:") {
        load_teams().into_iter().find(|t| t["id"].as_str() == Some(tid))
    } else {
        load_teams().into_iter().find(|t| t["name"].as_str() == Some(wanted.as_str()))
    };
    if let Some(team) = team_hit {
        let has_tools = body.get("tools").and_then(|t| t.as_array()).map(|a| !a.is_empty()).unwrap_or(false)
            || body["messages"].as_array().map(|a| a.iter().any(|m| {
                m["role"].as_str() == Some("tool")
                    || m.get("tool_calls").and_then(|t| t.as_array()).map(|x| !x.is_empty()).unwrap_or(false)
            })).unwrap_or(false)
            || body.get("tool_choice").map(|v| !v.is_null()).unwrap_or(false);
        if has_tools {
            return team_tool_round(app, team, body).await;
        }
        let req = ChatReq { instance: wanted.clone(), model: wanted.clone(), messages: body["messages"].as_array().cloned().unwrap_or_default(),
            stream: body["stream"].as_bool().unwrap_or(false), advanced: false, adv_perm: String::new(), adv_web: false,
            adv_reason: false, reasoning: false, effort: String::new(), max_tokens: body["max_tokens"].as_u64() };
        return chat_team(app.clone(), team, &req, false).await;
    }
    let Some(mut inst) = pick_instance(&app, &wanted).await else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "没有可用实例"}))).into_response();
    };
    if body_has_image(&body) && (inst.vision == "off" || inst.vision.is_empty()) {
        let list = app.instances.lock().await.clone();
        if let Some(v) = pick_vision_instance(&list, &inst.id) { inst = v; }
    }
    apply_instance_defaults(&mut body, &inst, "auto");
    if inst.url.is_empty() {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error": "实例没有地址"}))).into_response();
    }
    let served = served_model(&inst.url).await.unwrap_or_else(|| inst.id.clone());
    body["model"] = json!(served);
    body["timings_per_token"] = json!(true);
    if body.get("stream_options").is_none() { body["stream_options"] = json!({"include_usage": true}); }
    if body.get("prompt_cache_key").is_none() {
        body["prompt_cache_key"] = json!(cache_key(&body, &headers));
    }

    let url = format!("{}/v1/chat/completions", inst.url.trim_end_matches('/'));
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(1800)).build().unwrap();
    let resp = match cli.post(&url).json(&body).send().await {
        Ok(r) => r,
        Err(e) => return (StatusCode::BAD_GATEWAY, Json(json!({"error": e.to_string()}))).into_response(),
    };
    if !resp.status().is_success() {
        let code = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return (code, Json(json!({"error": text}))).into_response();
    }

    stream_out_speed(app.clone(), inst.id.clone(), resp, 12).await
}

async fn stream_out_speed(app: Arc<App>, iid: String, resp: reqwest::Response, keepalive_s: u64) -> Response {
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(32);
    let mut up = resp.bytes_stream();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(keepalive_s));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut saw = false;
        let mut pending = String::new();
        let mut dec_tps: Option<f64> = None;
        let mut pre_tps: Option<f64> = None;
        let t0 = std::time::Instant::now();
        let mut chars = 0usize;
        let mut first: Option<f64> = None;
        loop {
            tokio::select! {
                _ = tick.tick() => {
                    if !saw {
                        if tx.send(Ok(bytes::Bytes::from_static(b": keepalive\n\n"))).await.is_err() { break; }
                    }
                }
                chunk = up.next() => match chunk {
                    Some(Ok(b)) => {
                        if !saw && (b.windows(9).any(|w| w == b"\"content\"") || b.windows(12).any(|w| w == b"\"tool_calls\"")) { saw = true; }
                        pending.push_str(&String::from_utf8_lossy(&b));
                        while let Some(pos) = pending.find('\n') {
                            let line: String = pending.drain(..=pos).collect();
                            let line = line.trim();
                            let Some(d) = line.strip_prefix("data:") else { continue };
                            let d = d.trim(); if d.is_empty() || d == "[DONE]" { continue; }
                            if let Ok(j) = serde_json::from_str::<Value>(d) {
                                if let Some(t) = j.get("timings") {
                                    if let Some(v) = t["predicted_per_second"].as_f64() { dec_tps = Some(v); }
                                    if let Some(v) = t["prompt_per_second"].as_f64() { pre_tps = Some(v); }
                                }
                                let d0 = &j["choices"][0]["delta"];
                                if let Some(c) = d0["content"].as_str().or_else(|| d0["reasoning_content"].as_str()) {
                                    if first.is_none() { first = Some(t0.elapsed().as_secs_f64()); }
                                    chars += c.chars().count();
                                }
                            }
                        }
                        if tx.send(Ok(b)).await.is_err() { break; }
                    }
                    Some(Err(e)) => { let _ = tx.send(Err(std::io::Error::new(std::io::ErrorKind::Other, e))).await; break; }
                    None => break,
                }
            }
        }
        let total = t0.elapsed().as_secs_f64().max(0.01);
        let dec = dec_tps.unwrap_or_else(|| chars as f64 / total);
        let mut m = app.speed.lock().await;
        let old = m.get(&iid).cloned().unwrap_or(json!({}));
        m.insert(iid, json!({"dec": old["dec"].as_f64().unwrap_or(0.0),
            "pre": old["pre"].as_f64().unwrap_or(0.0), "ts": unix_secs(),
            "decode_tps": (dec*10.0).round()/10.0,
            "prefill_tps": pre_tps.map(|v|(v*10.0).round()/10.0).unwrap_or(0.0),
            "ttft": first, "ttft_ok": first.is_some(), "live": true}));
        if let Ok(t) = serde_json::to_string(&*m) { let _ = std::fs::write(paths::config("speed.json"), t); }
    });
    let body_stream = Body::from_stream(ReceiverStream::new(rx));
    Response::builder().status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .body(body_stream).unwrap()
}

async fn stream_out(resp: reqwest::Response, keepalive_s: u64) -> Response {
    // 原样转发；首个正文块到达前，每 keepalive_s 秒补一条 SSE 注释保活。
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(32);
    let mut up = resp.bytes_stream();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(keepalive_s));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut saw = false;
        loop {
            tokio::select! {
                _ = tick.tick() => {
                    if !saw {
                        if tx.send(Ok(bytes::Bytes::from_static(b": keepalive\n\n"))).await.is_err() { break; }
                    }
                }
                chunk = up.next() => match chunk {
                    Some(Ok(b)) => {
                        if !saw && (b.windows(9).any(|w| w == b"\"content\"") || b.windows(12).any(|w| w == b"\"tool_calls\"")) { saw = true; }
                        if tx.send(Ok(b)).await.is_err() { break; }
                    }
                    Some(Err(e)) => { let _ = tx.send(Err(std::io::Error::new(std::io::ErrorKind::Other, e))).await; break; }
                    None => break,
                }
            }
        }
    });
    let body_stream = Body::from_stream(ReceiverStream::new(rx));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .body(body_stream)
        .unwrap()
}


/// 把 MoeStrata 作为一个 DSH provider 写进 cordis.patch.yml（带备份，幂等）。
fn dsh_provider_value(insts: &[Instance]) -> serde_yaml::Value {
    let mut models = serde_yaml::Sequence::new();
    for i in insts.iter().filter(|x| !x.url.is_empty()) {
        let mut m = serde_yaml::Mapping::new();
        m.insert("id".into(), serde_yaml::Value::String(i.id.clone()));
        m.insert("name".into(), serde_yaml::Value::String(format!("{} · MoeStrata", if i.name.is_empty() { &i.id } else { &i.name })));
        m.insert("contextWindow".into(), serde_yaml::Value::Number((if i.ctx == 0 { 32768 } else { i.ctx } as u64).into()));
        m.insert("maxTokens".into(), serde_yaml::Value::Number((if i.max_tokens == 0 { 4096 } else { i.max_tokens } as u64).into()));
        if i.thinking {
            let mut eff = serde_yaml::Mapping::new();
            for e in ["low", "medium", "high", "xhigh"] { eff.insert(e.into(), e.into()); }
            m.insert("reasoningEfforts".into(), serde_yaml::Value::Mapping(eff));
        }
        let modalities = if i.vision != "off" && !i.vision.is_empty() { vec!["text", "image"] } else { vec!["text"] };
        m.insert("input".into(), serde_yaml::Value::Sequence(modalities.into_iter().map(|x| x.into()).collect()));
        models.push(serde_yaml::Value::Mapping(m));
    }
    let mut prov = serde_yaml::Mapping::new();
    prov.insert("baseURL".into(), "http://127.0.0.1:8788/v1".into());
    prov.insert("apiKey".into(), "local-moestrata".into());
    prov.insert("models".into(), serde_yaml::Value::Sequence(models));
    serde_yaml::Value::Mapping(prov)
}

async fn api_dsh_apply(State(app): State<Arc<App>>) -> Json<Value> {
    let path = std::env::var("MOESTRATA_DSH_PATCH").unwrap_or_else(|_| {
        format!("{}/.dsh/profiles/desktop/cordis.patch.yml", std::env::var("HOME").unwrap_or_default())
    });
    let p = PathBuf::from(&path);
    let Ok(text) = std::fs::read_to_string(&p) else {
        return Json(json!({"ok": false, "say": format!("读不到 {path}")}));
    };
    let _ = std::fs::write(format!("{path}.bak-moestrata"), &text);
    let mut doc: serde_yaml::Value = match serde_yaml::from_str(&text) {
        Ok(v) => v,
        Err(e) => return Json(json!({"ok": false, "say": format!("YAML 解析失败：{e}")})),
    };
    let insts = app.instances.lock().await.clone();
    // patch 是一个顶层数组：既有 id 定向条目，也有 {insert: [...]} 包一层
    let mut done = false;
    fn visit(entries: &mut serde_yaml::Sequence, insts: &[Instance]) -> bool {
        for e in entries.iter_mut() {
            if let Some(inner) = e.get_mut("insert").and_then(|v| v.as_sequence_mut()) {
                if visit(inner, insts) { return true; }
                continue;
            }
            if e.get("id").and_then(|v| v.as_str()) != Some("llm-pi-ai") { continue; }
            let Some(cfg) = e.get_mut("config").and_then(|c| c.as_mapping_mut()) else { continue };
            let provs = cfg.entry(serde_yaml::Value::String("providers".into()))
                .or_insert(serde_yaml::Value::Mapping(Default::default()));
            let Some(map) = provs.as_mapping_mut() else { continue };
            map.insert(serde_yaml::Value::String("moestrata".into()), dsh_provider_value(insts));
            return true;
        }
        false
    }
    let mut doc2 = doc.clone();
    if let Some(seq) = doc2.as_sequence_mut() { done = visit(seq, &insts); }
    if !done {
        if let Some(seq) = doc.get_mut("insert").and_then(|v| v.as_sequence_mut()) { done = visit(seq, &insts); }
    }
    if done { doc = doc2; }
    if !done { return Json(json!({"ok": false, "say": "没找到 llm-pi-ai 条目"})); }
    match serde_yaml::to_string(&doc) {
        Ok(out) => match std::fs::write(&p, out) {
            Ok(_) => Json(json!({"ok": true, "path": path, "note": "已写入，重启 DSH 生效；备份在 *.bak-moestrata"})),
            Err(e) => Json(json!({"ok": false, "say": format!("写回失败：{e}")})),
        },
        Err(e) => Json(json!({"ok": false, "say": format!("序列化失败：{e}")})),
    }
}

/// 生成 DSH 可用的 provider 片段（复制进 cordis.patch.yml 即可）。

async fn api_dsh_provider(State(app): State<Arc<App>>) -> Json<Value> {
    let insts = app.instances.lock().await.clone();
    let mut entry = serde_yaml::Mapping::new();
    entry.insert("id".into(), "llm-pi-ai".into());
    let mut cfg = serde_yaml::Mapping::new();
    let mut provs = serde_yaml::Mapping::new();
    provs.insert("moestrata".into(), dsh_provider_value(&insts));
    cfg.insert("providers".into(), serde_yaml::Value::Mapping(provs));
    entry.insert("config".into(), serde_yaml::Value::Mapping(cfg));
    let yml = serde_yaml::to_string(&vec![serde_yaml::Value::Mapping(entry)]).unwrap_or_default();
    Json(json!({"ok": true, "yaml": yml,
        "note": "把这一段并进 ~/.dsh/profiles/desktop/cordis.patch.yml 的 llm-pi-ai 条目，重启 DSH 生效；参数直接来自当前实例配置"}))
}

#[derive(Deserialize)]
struct ChatReq { #[serde(default)] instance: String, #[serde(default)] model: String,
                 messages: Vec<Value>, #[serde(default)] stream: bool,
                 #[serde(default)] advanced: bool,
                 #[serde(default)] adv_perm: String,
                 #[serde(default)] adv_web: bool,
                 #[serde(default)] adv_reason: bool,
                 #[serde(default)] reasoning: bool,
                 #[serde(default)] effort: String,
                 #[serde(default)] max_tokens: Option<u64> }

async fn served_model(url: &str) -> Option<String> {
    let c = reqwest::Client::builder().timeout(Duration::from_secs(3)).build().ok()?;
    let v: Value = c.get(format!("{}/v1/models", url.trim_end_matches('/'))).send().await.ok()?.json().await.ok()?;
    v["data"][0]["id"].as_str().map(|s| s.to_string())
}


/// 高级权限：只读文件 + MoeStrata 状态查询的工具
fn body_has_image(body: &Value) -> bool {
    body["messages"].as_array().map(|a| a.iter().any(|m| {
        m["content"].as_array().map(|c| c.iter().any(|x| {
            x["type"].as_str().map(|t| t == "image_url" || t == "image").unwrap_or(false)
        })).unwrap_or(false)
    })).unwrap_or(false)
}

fn apply_instance_defaults(body: &mut Value, inst: &Instance, effort: &str) {
    if inst.max_tokens > 0 {
        let cap = inst.max_tokens as u64;
        let cur = body["max_tokens"].as_u64().unwrap_or(cap);
        body["max_tokens"] = json!(cur.min(cap));
    }
    if effort == "off" || (!inst.thinking && effort == "auto") {
        body["chat_template_kwargs"] = json!({"enable_thinking": false});
        body.as_object_mut().map(|o| { o.remove("reasoning_effort"); });
    } else if inst.thinking && body.get("chat_template_kwargs").is_none() && body.get("reasoning_effort").is_none() {
        body["chat_template_kwargs"] = json!({"enable_thinking": true});
        body["reasoning_effort"] = json!("medium");
    }
}

fn pick_vision_instance(list: &[Instance], exclude_id: &str) -> Option<Instance> {
    list.iter().find(|x| x.id != exclude_id && !x.url.is_empty() && x.vision != "off" && !x.vision.is_empty()).cloned()
}

fn agent_tools(perm: &str, web: bool) -> Value {
    let mut t = vec![
        json!({"type":"function","function":{"name":"fs_list","description":"列出目录内容（限用户目录或 /data）",
            "parameters":{"type":"object","properties":{"path":{"type":"string","description":"绝对路径"}},"required":["path"]}}}),
        json!({"type":"function","function":{"name":"fs_read","description":"读取文本文件（最多 64KB）",
            "parameters":{"type":"object","properties":{"path":{"type":"string","description":"绝对路径"}},"required":["path"]}}}),
        json!({"type":"function","function":{"name":"moe_status","description":"查询 MoeStrata 的实例、调优与记忆表状态",
            "parameters":{"type":"object","properties":{}}}}),
    ];
    if perm == "workspace" || perm == "full" {
        t.push(json!({"type":"function","function":{"name":"fs_write","description": if perm=="workspace" { "在 MoeStrata 工作区创建/覆写文件" } else { "在允许范围内创建/覆写文件" },
            "parameters":{"type":"object","properties":{
                "path":{"type":"string","description":"绝对路径；workspace 权限只能写工作区"},
                "content":{"type":"string","description":"UTF-8 文本内容"}},"required":["path","content"]}}}));
    }
    if web {
        t.push(json!({"type":"function","function":{"name":"web_search","description":"用 Bing 搜索网页，返回标题/链接/摘要",
            "parameters":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}}}));
    }
    Value::Array(t)
}

fn agent_path_ok(p: &std::path::Path) -> bool {
    let c = match p.canonicalize() { Ok(c) => c, Err(_) => return false };
    let s = c.to_string_lossy();
    let user_home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    let in_home = !user_home.is_empty() && c.starts_with(&user_home);
    let in_moe = c.starts_with(crate::paths::home());
    (s.starts_with("/data/") || s == "/data" || in_home || in_moe)
        && !s.contains("/.ssh") && !s.contains("/.gnupg") && !s.contains("/.config/")
}

async fn agent_exec(app: &Arc<App>, perm: &str, name: &str, args: &Value) -> Value {
    let ws = crate::paths::home().join("workspace");
    agent_exec_in(app, perm, name, args, &ws).await
}
async fn agent_exec_in(app: &Arc<App>, perm: &str, name: &str, args: &Value, ws: &std::path::Path) -> Value {
    match name {
        "fs_list" => {
            let path = args["path"].as_str().unwrap_or("");
            if path.is_empty() { return json!({"error":"缺 path"}); }
            let pb = if std::path::Path::new(path).is_absolute() { std::path::PathBuf::from(path) } else { ws.join(path) };
            let p = pb.as_path();
            if !agent_path_ok(p) { return json!({"error":"路径不在允许范围（用户目录或 /data）"}); }
            let Ok(rd) = std::fs::read_dir(p) else { return json!({"error":"目录不存在或不可读"}); };
            let mut items = vec![];
            for e in rd.flatten().take(200) {
                let md = e.metadata().ok();
                items.push(json!({"name": e.file_name().to_string_lossy(),
                    "dir": md.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                    "bytes": md.map(|m| m.len()).unwrap_or(0)}));
            }
            json!({"path": path, "items": items, "count": items.len()})
        }
        "fs_read" => {
            let path = args["path"].as_str().unwrap_or("");
            let pb = if std::path::Path::new(path).is_absolute() { std::path::PathBuf::from(path) } else { ws.join(path) };
            let p = pb.as_path();
            if !agent_path_ok(p) { return json!({"error":"路径不在允许范围（用户目录或 /data）"}); }
            let Ok(md) = std::fs::metadata(p) else { return json!({"error":"文件不存在"}) };
            if md.is_dir() { return json!({"error":"这是目录，用 fs_list"}); }
            use std::io::Read;
            let mut f = match std::fs::File::open(p) { Ok(f) => f, Err(e) => return json!({"error": e.to_string()}) };
            let mut buf = vec![0u8; 65536];
            let n = f.read(&mut buf).unwrap_or(0);
            let bin = buf[..n].contains(&0);
            let text = String::from_utf8_lossy(&buf[..n]).to_string();
            json!({"path": path, "bytes": md.len(), "truncated": md.len() as usize > n,
                "binary": bin, "content": if bin { String::new() } else { text }})
        }
        "fs_write" => {
            if perm != "workspace" && perm != "full" { return json!({"error":"当前权限不允许写文件"}); }
            let path = args["path"].as_str().unwrap_or("");
            let content = args["content"].as_str().unwrap_or("");
            let pb = if std::path::Path::new(path).is_absolute() { std::path::PathBuf::from(path) } else { ws.join(path) };
            let p = pb.as_path();
            if perm == "workspace" {
                let base = ws.canonicalize().unwrap_or_else(|_| ws.to_path_buf());
                let target = p.canonicalize().unwrap_or_else(|_| {
                    let parent = p.parent().and_then(|d| d.canonicalize().ok());
                    match (parent, p.file_name()) { (Some(d), Some(n)) => d.join(n), _ => p.to_path_buf() }
                });
                if !target.starts_with(&base) { return json!({"error":format!("workspace 权限只能写 {}", ws.display())}); }
            } else if !agent_path_ok(p) {
                return json!({"error":"路径不在允许范围"});
            }
            if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
            match std::fs::write(p, content) {
                Ok(_) => json!({"path": p.to_string_lossy(), "bytes": content.len(), "ok": true}),
                Err(e) => json!({"error": e.to_string()}),
            }
        }
        "web_search" => {
            let q = args["query"].as_str().unwrap_or("");
            let hits = web_search_bing(q, 5).await;
            json!({"query": q, "results": hits})
        }
        "moe_status" => {
            let list = app.instances.lock().await.clone();
            let insts: Vec<Value> = list.iter().map(|x| json!({
                "id": x.id, "name": x.name, "engine": x.engine, "alive": !x.url.is_empty(),
                "ctx": x.ctx, "kv": x.kv, "model_file": x.model_file,
                "memory_table": x.memory_table,
                "engram": tuner::engram_info(&x.model_file, &x.engine)
            })).collect();
            let tunes = app.tune.lock().await.clone();
            let tuning: Vec<Value> = tunes.iter().map(|(k, v)| json!({"id": k, "phase": v["phase"], "current": v["current"], "done": v["done"], "total": v["total"]})).collect();
            json!({"instances": insts, "tuning": tuning})
        }
        _ => json!({"error": format!("未知工具 {name}")}),
    }
}

/// 高级权限的聊天：工具循环（只读），最后把工具痕迹与正文按 SSE 返回
async fn chat_advanced(app: &Arc<App>, inst: &Instance, model: &str, req: &ChatReq) -> Response {
    let perm = if req.adv_perm.is_empty() { "read".to_string() } else { req.adv_perm.clone() };
    let tools = agent_tools(&perm, req.adv_web);
    // 不注入 MoeStrata 人设/规则提示词；只保留用户自己的消息，避免模型注意力被系统提示带偏。
    let mut msgs: Vec<Value> = req.messages.clone();
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(600)).build().unwrap();
    let mut events: Vec<Value> = vec![];
    let mut content = String::new();
    let mut tot_prompt_n: u64 = 0; let mut tot_pred_n: u64 = 0;
    let mut tot_prompt_ms: f64 = 0.0; let mut tot_pred_ms: f64 = 0.0;
    let mut tot_cache: u64 = 0; let mut last_prompt_tokens: u64 = 0;
    let mut ttft: f64 = 0.0; let mut calls = 0usize;
    let mut reasoning = String::new();
    for _ in 0..5 {
        let body = json!({"model": model, "messages": msgs, "tools": tools,
            "tool_choice": "auto", "max_tokens": 2048, "stream": false});
        let resp = match cli.post(format!("{}/v1/chat/completions", inst.url.trim_end_matches('/'))).json(&body).send().await {
            Ok(r) => r,
            Err(e) => return (StatusCode::BAD_GATEWAY, Json(json!({"error": e.to_string()}))).into_response(),
        };
        if !resp.status().is_success() {
            let code = resp.status(); let text = resp.text().await.unwrap_or_default();
            return (code, Json(json!({"error": format!("该模型可能不支持工具调用：{text}")}))).into_response();
        }
        let v: Value = resp.json().await.unwrap_or(json!({}));
        calls += 1;
        if let Some(t) = v.get("timings") {
            let pn = t["prompt_n"].as_u64().unwrap_or(0);
            let dn = t["predicted_n"].as_u64().unwrap_or(0);
            let pms = t["prompt_ms"].as_f64().unwrap_or(0.0);
            let dms = t["predicted_ms"].as_f64().unwrap_or(0.0);
            tot_prompt_n += pn; tot_pred_n += dn; tot_prompt_ms += pms; tot_pred_ms += dms;
            tot_cache += t["cache_n"].as_u64().unwrap_or(0);
            if calls == 1 { ttft = pms / 1000.0; }
        }
        if let Some(u) = v.get("usage") {
            last_prompt_tokens = u["prompt_tokens"].as_u64().unwrap_or(last_prompt_tokens);
        }
        let msg = v["choices"][0]["message"].clone();
        if let Some(r) = msg["reasoning_content"].as_str() { if !r.is_empty() { reasoning.push_str(r); reasoning.push('\n'); } }
        if let Some(c) = msg["content"].as_str() { if !c.is_empty() { content.push_str(c); } }
        let calls = msg["tool_calls"].as_array().cloned().unwrap_or_default();
        if calls.is_empty() { break; }
        msgs.push(msg.clone());
        for c in calls {
            let name = c["function"]["name"].as_str().unwrap_or("");
            let args: Value = serde_json::from_str(c["function"]["arguments"].as_str().unwrap_or("{}")).unwrap_or(json!({}));
            let result = agent_exec(app, &perm, name, &args).await;
            let summary = match name {
                "fs_list" => format!("列出 {}", args["path"].as_str().unwrap_or("")),
                "fs_read" => format!("读取 {}", args["path"].as_str().unwrap_or("")),
                "moe_status" => "查询 MoeStrata 状态".to_string(),
                _ => name.to_string(),
            };
            let file = result["path"].as_str().unwrap_or("").to_string();
            events.push(json!({"name": name, "summary": summary, "result": result, "file": file}));
            msgs.push(json!({"role":"tool", "tool_call_id": c["id"], "content": serde_json::to_string(&result).unwrap_or_default()}));
        }
    }
    // 工具调用结束后模型没给正文：禁掉工具，强制它基于已拿到的结果总结一次
    if content.trim().is_empty() && !events.is_empty() {
        msgs.push(json!({"role":"user", "content":"请基于上面已经执行过的工具结果，直接用中文回答用户最初的问题；不要再调用任何工具，也不要只重复文件路径。"}));
        let body = json!({"model": model, "messages": msgs, "max_tokens": 2048, "stream": false});
        if let Ok(resp) = cli.post(format!("{}/v1/chat/completions", inst.url.trim_end_matches('/'))).json(&body).send().await {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    if let Some(t) = v.get("timings") {
                        tot_pred_n += t["predicted_n"].as_u64().unwrap_or(0);
                        tot_pred_ms += t["predicted_ms"].as_f64().unwrap_or(0.0);
                    }
                    if let Some(c) = v["choices"][0]["message"]["content"].as_str() {
                        content.push_str(c);
                    }
                }
            }
        }
    }
    // 高级模式也把真实 timings 写进监控，避免监控只对普通对话生效
    {
        let dec = if tot_pred_ms > 0.0 { tot_pred_n as f64 / (tot_pred_ms / 1000.0) } else { 0.0 };
        let pre = if tot_prompt_ms > 0.0 { tot_prompt_n as f64 / (tot_prompt_ms / 1000.0) } else { 0.0 };
        record_speed(app, &inst.id, dec, pre, if ttft > 0.0 { Some(ttft) } else { None }).await;
    }
    // 合成 SSE：推理过程 + 工具痕迹 + 正文
    let mut out = String::new();
    if !reasoning.trim().is_empty() {
        out.push_str(&format!("data: {}\n\n", json!({"moestrata_reasoning": reasoning})));
    }
    for ev in &events {
        out.push_str(&format!("data: {}\n\n", json!({"moestrata_tool": {"name": ev["name"], "summary": ev["summary"], "file": ev["file"]}})));
    }
    if content.trim().is_empty() {
        content = format!("模型执行了 {} 次工具调用，但没有生成总结正文。可以重试，或换用能总结工具结果的模型。", events.len());
    }
    let chars: Vec<char> = content.chars().collect();
    for chunk in chars.chunks(160) {
        let t: String = chunk.iter().collect();
        out.push_str(&format!("data: {}\n\n", json!({"choices":[{"delta":{"content":t}}]})));
    }
    if calls > 0 {
        let stats = json!({"moestrata_stats": {
            "ttft": ttft,
            "prompt_tokens": last_prompt_tokens,
            "completion_tokens": tot_pred_n,
            "predicted_n": tot_pred_n,
            "predicted_ms": tot_pred_ms,
            "prompt_n": tot_prompt_n,
            "prompt_ms": tot_prompt_ms,
            "prompt_per_second": if tot_prompt_ms > 0.0 { tot_prompt_n as f64 * 1000.0 / tot_prompt_ms } else { 0.0 },
            "predicted_per_second": if tot_pred_ms > 0.0 { tot_pred_n as f64 * 1000.0 / tot_pred_ms } else { 0.0 },
            "cache_n": tot_cache,
            "advanced": true
        }});
        out.push_str(&format!("data: {}\n\n", stats));
    }
    out.push_str("data: [DONE]\n\n");
    Response::builder().status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .body(Body::from(out)).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}


async fn api_chat(State(app): State<Arc<App>>, Json(req): Json<ChatReq>) -> Response {
    if let Some(tid) = req.instance.strip_prefix("team:") {
        let team = load_teams().into_iter().find(|t| t["id"].as_str() == Some(tid));
        let Some(team) = team else { return (StatusCode::NOT_FOUND, "没有这个团队").into_response() };
        return chat_team(app.clone(), team, &req, true).await;
    }
    if let Some(cid) = req.instance.strip_prefix("cloud:") {
        let Some(c) = load_cloud().into_iter().find(|x| x.id == cid) else {
            return (StatusCode::NOT_FOUND, Json(json!({"error":"云端 provider 不存在"}))).into_response();
        };
        let (base, headers) = cloud_auth(&c);
        let prof = c.models.get(&c.model).cloned().unwrap_or(Value::Null);
        let mt = req.max_tokens.unwrap_or_else(|| prof["max_tokens"].as_u64().unwrap_or(c.max_tokens as u64));
        let mut body = json!({"model": c.model, "messages": req.messages, "stream": true, "max_tokens": mt});
        if prof["reasoning"].as_bool().unwrap_or(false) {
            let mut eff = prof["effort"].as_str().unwrap_or("medium").to_string();
            if !req.effort.is_empty() && req.effort != "auto" { eff = req.effort.clone(); }
            if eff != "off" { body["reasoning_effort"] = json!(eff); }
        }
        let mut rb = cloud_client(&c).post(format!("{base}/chat/completions")).json(&body);
        for (k, v) in headers { rb = rb.header(k, v); }
        let resp = match rb.send().await {
            Ok(r) => r,
            Err(e) => return (StatusCode::BAD_GATEWAY, Json(json!({"error": e.to_string()}))).into_response(),
        };
        if !resp.status().is_success() {
            let code = resp.status(); let text = resp.text().await.unwrap_or_default();
            return (code, Json(json!({"error": text}))).into_response();
        }
        let body = Body::from_stream(resp.bytes_stream());
        return Response::builder().status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
            .header(header::CACHE_CONTROL, "no-cache")
            .body(body).unwrap();
    }
    let list = app.instances.lock().await.clone();
    let inst = list.iter().find(|x| x.id == req.instance)
        .or_else(|| list.iter().find(|x| !x.url.is_empty()));
    let Some(inst0) = inst else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "没有可用实例"}))).into_response();
    };
    let mut inst = inst0.clone();
    let body_for_img = json!({"messages": req.messages});
    if body_has_image(&body_for_img) && (inst.vision == "off" || inst.vision.is_empty()) {
        if let Some(v) = pick_vision_instance(&list, &inst.id) { inst = v; }
    }
    let url = format!("{}/v1/chat/completions", inst.url.trim_end_matches('/'));
    // 引擎只认自己加载的模型名，实例 id 往往不一致，先问 /v1/models
    let served = served_model(&inst.url).await.unwrap_or_else(|| inst.id.clone());
    if req.advanced {
        return chat_advanced(&app, &inst, &served, &req).await;
    }
    let body = json!({
        "model": served, "messages": req.messages, "stream": true,
        "max_tokens": req.max_tokens.unwrap_or(4096),
        "stream_options": {"include_usage": true},
        "timings_per_token": true,
    });
    let mut body = body;
    let eff = if req.effort.is_empty() { "auto".to_string() } else { req.effort.clone() };
    if eff == "off" {
        body["chat_template_kwargs"] = json!({"enable_thinking": false});
        body["reasoning_effort"] = json!("low");
    } else if eff != "auto" {
        body["chat_template_kwargs"] = json!({"enable_thinking": true});
        body["reasoning_effort"] = json!(eff);
    } else if req.reasoning || req.adv_reason {
        body["chat_template_kwargs"] = json!({"enable_thinking": true});
        body["reasoning_effort"] = json!("high");
    } else {
        apply_instance_defaults(&mut body, &inst, &eff);
    }
    apply_instance_defaults(&mut body, &inst, &eff);
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(1800)).build().unwrap();
    let resp = match cli.post(&url).json(&body).send().await {
        Ok(r) => r,
        Err(e) => return (StatusCode::BAD_GATEWAY, Json(json!({"error": e.to_string()}))).into_response(),
    };
    if !resp.status().is_success() {
        let code = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return (code, Json(json!({"error": text}))).into_response();
    }
    // 透传 SSE，同时统计实时解码/预填速度（llama.cpp 的 /metrics 在 MTP 下不计数）
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(64);
    {
        let app2 = app.clone();
        let iid = inst.id.clone();
        tokio::spawn(async move {
            use futures_util::StreamExt;
            let mut up = resp.bytes_stream();
            let mut pending = String::new();
            let mut dec_tps: Option<f64> = None;
            let mut pre_tps: Option<f64> = None;
            let t0 = std::time::Instant::now();
            let mut chars = 0usize;
            let mut first: Option<f64> = None;
            while let Some(chunk) = up.next().await {
                let Ok(b) = chunk else { break };
                pending.push_str(&String::from_utf8_lossy(&b));
                while let Some(pos) = pending.find('\n') {
                    let line: String = pending.drain(..=pos).collect();
                    let line = line.trim();
                    let Some(d) = line.strip_prefix("data:") else { continue };
                    let d = d.trim(); if d.is_empty() || d == "[DONE]" { continue; }
                    if let Ok(j) = serde_json::from_str::<Value>(d) {
                        if let Some(t) = j.get("timings") {
                            if let Some(v) = t["predicted_per_second"].as_f64() { dec_tps = Some(v); }
                            if let Some(v) = t["prompt_per_second"].as_f64() { pre_tps = Some(v); }
                        }
                        let d0 = &j["choices"][0]["delta"];
                        if let Some(c) = d0["content"].as_str().or_else(|| d0["reasoning_content"].as_str()) {
                            if first.is_none() { first = Some(t0.elapsed().as_secs_f64()); }
                            chars += c.chars().count();
                        }
                    }
                }
                if tx.send(Ok(b)).await.is_err() { break; }
            }
            let total = t0.elapsed().as_secs_f64().max(0.01);
            let dec = dec_tps.unwrap_or_else(|| chars as f64 / total);
            let mut m = app2.speed.lock().await;
            m.insert(iid, json!({"decode_tps": (dec*10.0).round()/10.0,
                "prefill_tps": pre_tps.map(|v|(v*10.0).round()/10.0).unwrap_or(0.0),
                "ttft": first, "ts": unix_secs(), "live": true}));
        });
    }
    let body = Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(rx));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .header(header::CONNECTION, "keep-alive")
        .body(body)
        .unwrap()
}

async fn api_health() -> Json<Value> {
    Json(json!({"ok": true, "app": "MoeStrata", "version": env!("CARGO_PKG_VERSION"), "ts": now()}))
}

async fn diagnostics_data(app: &Arc<App>) -> Value {
    let insts: Vec<Value> = app.instances.lock().await.iter().map(|i| json!({
        "id": i.id, "name": i.name, "engine": i.engine, "model": i.model_file,
        "ctx": i.ctx, "kv": i.kv, "ubatch": i.ubatch, "batch": i.batch,
        "threads": i.threads, "ncmoe": i.ncmoe, "gpu": i.gpu, "url": i.url
    })).collect();
    let mut reports: Vec<String> = vec![];
    if let Ok(rd) = std::fs::read_dir(crate::paths::home().join("tuning")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".json") { reports.push(n); }
        }
    }
    reports.sort(); reports.reverse(); reports.truncate(40);
    let sys = system::report_cached(false);
    json!({
        "generated": unix_secs(),
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "errors": diag::list(),
        "instances": insts,
        "tuning_reports": reports,
        "system": sys["data"]
    })
}

async fn api_diagnostics(State(app): State<Arc<App>>) -> Json<Value> {
    Json(json!({"ok": true, "data": diagnostics_data(&app).await}))
}

async fn api_diagnostics_export(State(app): State<Arc<App>>) -> Response {
    let body = serde_json::to_string_pretty(&diagnostics_data(&app).await).unwrap_or_default();
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::CONTENT_DISPOSITION, "attachment; filename=moestrata-diagnostics.json")
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn diag_endpoint() -> String {
    std::fs::read_to_string(paths::config("diagnostics.json")).ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["endpoint"].as_str().map(|x| x.to_string()))
        .unwrap_or_default()
}

async fn api_diagnostics_upload(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Json<Value> {
    let endpoint = body["endpoint"].as_str().filter(|x| !x.trim().is_empty())
        .map(|x| x.to_string()).unwrap_or_else(diag_endpoint);
    if endpoint.trim().is_empty() {
        return Json(json!({"ok": false, "say": "没有配置诊断收集地址（config/diagnostics.json 或请求里的 endpoint）"}));
    }
    let data = diagnostics_data(&app).await;
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(20)).build();
    let Ok(cli) = cli else { return Json(json!({"ok": false, "say": "HTTP 客户端创建失败"})); };
    match cli.post(&endpoint).json(&data).send().await {
        Ok(r) if r.status().is_success() => Json(json!({"ok": true, "status": r.status().as_u16()})),
        Ok(r) => Json(json!({"ok": false, "say": format!("收集端返回 {}", r.status())})),
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

fn ver_tuple(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split(['.', '-']).filter_map(|x| x.parse::<u64>().ok()).collect()
}

fn repo_root() -> Option<std::path::PathBuf> {
    let cands = [std::env::var("MOESTRATA_REPO").ok().map(std::path::PathBuf::from),
        Some(std::path::PathBuf::from("/home/qianzhe/moestrata")),
        std::env::current_dir().ok()];
    for c in cands.into_iter().flatten() {
        if c.join(".git").exists() { return Some(c); }
    }
    None
}

fn git_head(repo: &std::path::Path) -> String {
    std::process::Command::new("git").arg("-C").arg(repo).args(["rev-parse", "--short", "HEAD"]).output()
        .ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

async fn api_version() -> Json<Value> {
    let cur = env!("CARGO_PKG_VERSION").to_string();
    let repo = repo_root();
    let commit = repo.as_ref().map(|r| git_head(r)).unwrap_or_default();
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(8)).build().unwrap();
    let url = "https://api.github.com/repos/humbletime/MoeStrata/releases/latest";
    let mut latest = String::new(); let mut release_url = "https://github.com/humbletime/MoeStrata/releases".to_string();
    let mut notes = String::new();
    if let Ok(r) = cli.get(url).header("User-Agent", "MoeStrata").send().await {
        if r.status().is_success() {
            if let Ok(v) = r.json::<Value>().await {
                latest = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
                if let Some(u) = v["html_url"].as_str() { release_url = u.to_string(); }
                notes = v["body"].as_str().unwrap_or("").chars().take(1200).collect();
            }
        }
    }
    if latest.is_empty() {
        let out = std::process::Command::new("git")
            .args(["ls-remote", "--tags", "https://github.com/humbletime/MoeStrata.git"])
            .output();
        if let Ok(o) = out {
            let txt = String::from_utf8_lossy(&o.stdout);
            let mut best = String::new();
            for line in txt.lines() {
                if let Some(t) = line.split("refs/tags/").nth(1) {
                    let t = t.trim().trim_end_matches("^{}").trim_start_matches('v');
                    if ver_tuple(t) > ver_tuple(&best) { best = t.to_string(); }
                }
            }
            latest = best;
        }
    }
    if latest.is_empty() {
        let tags = "https://api.github.com/repos/humbletime/MoeStrata/tags";
        if let Ok(r) = cli.get(tags).header("User-Agent", "MoeStrata").send().await {
            if r.status().is_success() {
                if let Ok(v) = r.json::<Value>().await {
                    latest = v[0]["name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
                }
            }
        }
    }
    let update = !latest.is_empty() && ver_tuple(&latest) > ver_tuple(&cur);
    Json(json!({
        "ok": true, "version": cur, "commit": commit,
        "latest": latest, "update_available": update,
        "release_url": release_url, "notes": notes,
        "can_update": repo.is_some(),
        "repo": repo.map(|p| p.to_string_lossy().to_string()).unwrap_or_default()
    }))
}

async fn api_version_update() -> Json<Value> {
    let Some(repo) = repo_root() else {
        return Json(json!({"ok": false, "say": "当前是打包安装，没有 Git 工作区；请从 releases 下载覆盖。"}));
    };
    let out = std::process::Command::new("git").arg("-C").arg(&repo)
        .args(["pull", "--ff-only"])
        .output();
    match out {
        Ok(o) => {
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            Json(json!({"ok": o.status.success(), "say": if o.status.success() { "已更新源码；请重新编译并重启服务".to_string() } else { "更新失败".to_string() }, "log": text.chars().take(3000).collect::<String>()}))
        }
        Err(e) => Json(json!({"ok": false, "say": e.to_string()})),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    diag::install_panic_hook();
    // 本机引擎一般不在系统 PATH 里，启动时补上常见目录
    {
        let mut path = std::env::var("PATH").unwrap_or_default();
        let home_local = std::env::var("HOME").map(|h| format!("{h}/.local/bin")).unwrap_or_default();
        for extra in ["/opt/homebrew/bin", "/usr/local/bin", "/data/apps/basalt/bin",
                      "/data/opt/llama-cpp-giga/build/bin", "/data/apps/llama.cpp/build/bin",
                      home_local.as_str()] {
            if extra.is_empty() { continue; }
            if PathBuf::from(extra).is_dir() { path = format!("{extra}:{path}"); }
        }
        std::env::set_var("PATH", path);
    }
    let app = Arc::new(App {
        instances: Mutex::new(load_instances()),
        children: Mutex::new(HashMap::new()),
        vers: Arc::new(Mutex::new(HashMap::new())),
        jobs: { assets::reap_stale_dl_procs(); assets::load_jobs() },
        tune: Mutex::new(HashMap::new()),
        speed: Mutex::new(load_speed()),
    });
    tokio::spawn(auto_register_loop(app.clone()));
    {
        let app2 = app.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(2)).await;
                let m = app2.jobs.lock().await;
                assets::save_jobs(&m);
            }
        });
    }
    let ui_dir = std::env::var("MOESTRATA_UI").ok().filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| moe_home().join("ui"));
    let ui = ServeDir::new(ui_dir.to_string_lossy().to_string());
    let router = Router::new()
        .route("/api/health", get(api_health))
        .route("/api/diagnostics", get(api_diagnostics))
        .route("/api/diagnostics/export", get(api_diagnostics_export))
        .route("/api/diagnostics/upload", post(api_diagnostics_upload))
        .route("/api/version", get(api_version))
        .route("/api/version/update", post(api_version_update))
        .route("/api/engines", get(api_engines))
        .route("/api/instances", get(api_instances).post(api_instances_save))
        .route("/api/sessions", get(api_sessions).post(api_session_create))
        .route("/api/sessions/:id", get(api_session_get).patch(api_session_update).delete(api_session_delete))
        .route("/api/instances/:id/start", post(api_start))
        .route("/api/instances/:id/preview", get(api_preview))
        .route("/api/instances/:id", axum::routing::delete(api_instance_delete).patch(api_patch_instance))
        .route("/api/instances/:id/autotune", post(api_autotune))
        .route("/api/instances/:id/deep_tune", post(api_deep_tune))
        .route("/api/instances/:id/ai_tune", post(api_ai_tune))
        .route("/api/instances/:id/tune_status", get(api_tune_status))
        .route("/api/tuning/settings", get(api_tuning_settings).post(api_tuning_settings_set))
        .route("/api/teams", get(api_teams_get).post(api_teams_save))
        .route("/api/team/live", get(api_team_live))
        .route("/api/team/ws", get(api_team_ws).post(api_team_ws_set))
        .route("/api/teams/delete", post(api_teams_delete))
        .route("/api/instances/:id/tune_strategy", get(api_tune_strategy))
        .route("/api/instances/:id/tune_plan", post(api_tune_plan))
        .route("/api/tune/deps/install", post(api_tune_deps_install))
        .route("/api/quickdeploy", post(api_quickdeploy))
        .route("/api/engines/install", post(api_install))
        .route("/api/engines/storage", get(api_engines_storage).post(api_engines_storage_set))
        .route("/api/engines/install/status", get(api_install_status))
        .route("/api/engines/source", post(api_engine_source))
        .route("/api/engines/source/build", post(api_engine_build))
        .route("/api/engines/native/update", post(api_engine_native_update))
        .route("/api/engines/native/status", get(api_engine_native_status))
        .route("/api/engines/source/build/status", get(api_engine_build_status))
        .route("/api/engines/source/status", get(api_engine_source_status))
        .route("/api/engines/installed", get(api_installed))
        .route("/api/system", get(api_system))
        .route("/api/system/live", get(api_system_live))
        .route("/api/system/memory", post(api_memory_priv))
        .route("/api/debug", get(api_debug))
        .route("/api/advisor/context", get(api_advisor_context))
        .route("/api/advisor/chat", post(api_advisor_chat))
        .route("/api/cloud", get(api_cloud_list).post(api_cloud_save))
        .route("/api/cloud/vendors", get(api_cloud_vendors))
        .route("/api/engram/find", post(api_engram_find))
        .route("/api/engram/fetch", post(api_engram_fetch))
        .route("/api/engram/fetch/status", get(api_engram_fetch_status))
        .route("/api/engram/repack", post(api_engram_repack))
        .route("/api/engram/repack/status", get(api_engram_repack_status))
        .route("/api/cloud/models", post(api_cloud_models))
        .route("/api/cloud/guess", post(api_cloud_guess))
        .route("/api/guess/instance", post(api_instance_guess))
        .route("/api/cloud/test", post(api_cloud_test))
        .route("/api/cloud/delete", post(api_cloud_delete))
        .route("/api/instances/:id/stop", post(api_stop))
        .route("/api/engines/:id/assets", get(api_engine_assets))
        .route("/api/engines/download", post(api_download))
        .route("/api/market/ms_token", get(api_ms_token_get).post(api_ms_token))
        .route("/api/market/readme", get(api_market_readme))
        .route("/api/models/download", post(api_model_download))
        .route("/api/models/recent", get(api_recent_models))
        .route("/api/translate", post(api_translate))
        .route("/api/storage", get(api_storage).post(api_storage_set))
        .route("/api/storage/move", post(api_storage_move))
        .route("/api/convert/tools", get(api_convert_tools))
        .route("/api/convert/suggest", post(api_convert_suggest))
        .route("/api/convert/checkpoint/find", post(api_convert_find_checkpoint))
        .route("/api/nvfp4/auto", post(api_nvfp4_auto))
        .route("/api/nvfp4/auto/status", get(api_nvfp4_auto_status))
        .route("/api/convert/checkpoint/download", post(api_convert_download_checkpoint))
        .route("/api/convert/checkpoint/status", get(api_convert_checkpoint_status))
        .route("/api/convert", post(api_convert))
        .route("/api/convert/status", get(api_convert_status))
        .route("/api/download/settings", get(api_dl_settings).post(api_dl_settings_set))
        .route("/api/download/probe", post(api_dl_probe))
        .route("/api/download/probe/stream", post(api_dl_probe_stream))
        .route("/api/downloads", get(api_downloads))
        .route("/api/downloads/cancel", post(api_download_cancel))
        .route("/api/downloads/:id", axum::routing::delete(api_download_delete))
        .route("/api/open", get(api_open_path))
        .route("/api/file", get(api_file))
        .route("/api/preview", get(api_file_preview))
        .route("/api/workspaces", get(api_workspaces))
        .route("/api/fs/browse", get(api_fs_browse))
        .route("/api/workspace/link", post(api_workspace_link))
        .route("/api/fs/mkdir", post(api_fs_mkdir))
        .route("/api/workspace/list", get(api_workspace_list))
        .route("/api/workspace/create", post(api_workspace_create))
        .route("/api/downloads/pause", post(api_download_pause))
        .route("/api/downloads/resume", post(api_download_resume))
        .route("/api/downloads/switch_source", post(api_download_switch))
        .route("/api/market", get(api_market))
        .route("/api/market/feed", get(api_market_feed))
        .route("/api/market/detail", get(api_market_detail))
        .route("/api/market/memtables", get(api_market_memtables))
        .route("/api/market/memtable/download", post(api_market_memtable_download))
        .route("/api/market/memtable/status", get(api_market_memtable_status))
        .route("/api/chat", post(api_chat))
        .route("/v1/models", get(api_v1_models))
        .route("/v1/chat/completions", post(api_v1_chat))
        .route("/api/dsh/provider", get(api_dsh_provider))
        .route("/api/dsh/apply", post(api_dsh_apply))
        .fallback_service(ui)
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn(no_store))
        // 放开请求体上限：DSH 等 OpenAI 兼容客户端每轮发全量历史，默认 2MB 会 413
        .layer(axum::extract::DefaultBodyLimit::disable())
        .with_state(app);

    let addr = std::env::var("MOESTRATA_ADDR").unwrap_or_else(|_| "127.0.0.1:8788".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("MoeStrata on http://{addr}");
    axum::serve(listener, router).await?;
    Ok(())
}
