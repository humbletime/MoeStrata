//! 引擎发布资产：抓 GitHub release 的 expanded_assets 页面（免 API 限流），
//! 按平台/架构/加速器分类，供 UI 选择「适合自己电脑」的那一包，并支持下载。

use serde::Serialize;
use serde_json::{json, Value};
use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::Mutex;

#[derive(Clone, Debug, Serialize)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: String,
    pub os: String,
    pub arch: String,
    pub accel: String,
}

fn classify(name: &str) -> (String, String, String) {
    let n = name.to_lowercase();
    let os = if n.contains("win") { "win" }
        else if n.contains("macos") || n.contains("osx") || n.contains("darwin") { "macos" }
        else if n.contains("android") { "android" }
        else if n.contains("ios") { "ios" }
        else if n.contains("ubuntu") || n.contains("linux") { "linux" }
        else { "other" };
    let arch = if n.contains("arm64") || n.contains("aarch64") { "arm64" }
        else if n.contains("x64") || n.contains("x86_64") || n.contains("amd64") { "x64" }
        else if n.contains("arm") { "arm" }
        else { "any" };
    let accel = if n.contains("cuda") || n.contains("cublas") { "cuda" }
        else if n.contains("vulkan") { "vulkan" }
        else if n.contains("rocm") || n.contains("hip") { "rocm" }
        else if n.contains("metal") { "metal" }
        else if n.contains("sycl") { "sycl" }
        else { "cpu" };
    (os.into(), arch.into(), accel.into())
}

fn unescape(s: &str) -> String {
    s.replace("&amp;", "&").replace("&quot;", "\"").replace("&#39;", "'")
}

/// 从 expanded_assets HTML 里抠出 (name, href, size)。
fn parse(html: &str, repo: &str) -> Vec<(String, String, String)> {
    let mut out = vec![];
    let mut rest = html;
    while let Some(i) = rest.find("/releases/download/") {
        // 往回找最近的 href="，把仓库段一起拿上
        let before = &rest[..i];
        let Some(h) = before.rfind("href=\"") else { rest = &rest[i + 18..]; continue };
        let start = h + 6;
        let tail = &rest[start..];
        let Some(end) = tail.find('"') else { break };
        let href = &tail[..end];
        let name = href.rsplit('/').next().unwrap_or("").to_string();
        let after = &tail[end..];
        let window = &after[..after.len().min(3000)];
        let mut size = String::new();
        for tok in [" MB", " GB", " KB"] {
            if let Some(p) = window.find(tok) {
                let head = &window[..p];
                let digits: String = head
                    .chars()
                    .rev()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                if !digits.is_empty() { size = format!("{digits}{tok}"); break; }
            }
        }
        out.push((name, format!("https://github.com{href}"), size));
        rest = &tail[end..];
    }
    let _ = repo;
    out
}

pub async fn list(repo: &str, tag: &str) -> Vec<Asset> {
    let url = format!("https://github.com/{repo}/releases/expanded_assets/{tag}");
    let cli = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().unwrap();
    let html = match cli.get(&url).header("User-Agent", "MoeStrata/0.1").send().await {
        Ok(r) => r.text().await.unwrap_or_default(),
        Err(_) => String::new(),
    };
    let mut seen = std::collections::HashSet::new();
    parse(&html, repo)
        .into_iter()
        .filter(|(n, _, _)| seen.insert(n.clone()))
        .map(|(name, url, size)| {
            let (os, arch, accel) = classify(&name);
            let _ = unescape(&name);
            Asset { name, url, size, os, arch, accel }
        })
        .collect()
}

// ---------------------------------------------------------------- downloads
#[derive(Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub engine: String,
    pub name: String,
    pub url: String,
    pub total: u64,
    pub done: u64,
    pub state: String, // running | done | failed
    pub say: String,
    pub path: String,
    pub speed_bps: f64,
    pub eta_s: f64,
    pub mirror: String,
    pub proxy: bool,
    pub chunks_done: u64,
    pub chunks_total: u64,
    #[serde(default)] pub rel: String,
    #[serde(default)] pub dest: String,
    #[serde(default)] pub live: bool,
    #[serde(skip, default)] pub cancel: Arc<std::sync::atomic::AtomicBool>,
}

pub type Jobs = Arc<Mutex<HashMap<String, Job>>>;

fn jobs_path() -> PathBuf { crate::paths::config("download-jobs.json") }

/// 启动时读回下载记录：上次在跑的任务标成暂停，记录本身不清
pub fn load_jobs() -> Jobs {
    let mut map = HashMap::new();
    if let Ok(t) = std::fs::read_to_string(jobs_path()) {
        if let Ok(list) = serde_json::from_str::<Vec<Job>>(&t) {
            for mut j in list {
                j.live = false;
                j.speed_bps = 0.0;
                j.eta_s = 0.0;
                if j.state == "running" {
                    j.state = "paused".into();
                    j.say = "服务重启，任务已暂停；点继续恢复".into();
                }
                map.insert(j.id.clone(), j);
            }
        }
    }
    Arc::new(Mutex::new(map))
}

pub fn save_jobs(map: &HashMap<String, Job>) {
    let list: Vec<Job> = map.values().cloned().collect();
    if let Ok(t) = serde_json::to_string_pretty(&list) {
        if let Some(d) = jobs_path().parent() { let _ = std::fs::create_dir_all(d); }
        let _ = std::fs::write(jobs_path(), t);
    }
}

pub fn new_jobs() -> Jobs { Arc::new(Mutex::new(HashMap::new())) }

pub fn engine_dir() -> PathBuf {
    let base = crate::storage::models_dir();
    let d = base.join("downloads");
    let _ = std::fs::create_dir_all(&d);
    d
}

// ---------------------------------------------------------------- 高速下载器
// 多镜像测速 + 多连接分段 + 断点续传 + 实时速度/ETA
use serde::{Deserialize};
use std::io::{Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cfg {
    pub mirrors: Vec<String>,
    pub threads: usize,
    pub chunk_mb: usize,
    pub auto: bool,
    pub mirror: String,
    #[serde(default)]
    pub proxy: String,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg {
            mirrors: vec![
                "".into(),
                "https://gh-proxy.com/".into(),
                "https://ghfast.top/".into(),
                "https://ghproxy.net/".into(),
            ],
            threads: 16,
            chunk_mb: 16,
            auto: true,
            mirror: "".into(),
            proxy: String::new(),
        }
    }
}

fn cfg_path() -> PathBuf { crate::paths::config("download.json") }

pub fn load_cfg() -> Cfg {
    std::fs::read_to_string(cfg_path()).ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_cfg(c: &Cfg) -> std::io::Result<()> {
    let p = cfg_path();
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(p, serde_json::to_string_pretty(c).unwrap_or_default())
}

/// 国内源（魔搭 / hf-mirror）强制直连，不走任何代理；其余源才按下载设置走代理
pub(crate) fn client_for(url: &str, timeout: u64) -> reqwest::Client {
    let cfg = load_cfg();
    let domestic = url.contains("modelscope.cn") || url.contains("hf-mirror.com");
    let mut b = reqwest::Client::builder().timeout(Duration::from_secs(timeout))
        .connect_timeout(Duration::from_secs(10));
    // Clash TUN 会把域名解析成 198.18.x.x 假 IP 并走代理；绕过假 IP，优先直连 IPv6/真实地址
    if domestic {
        use std::net::ToSocketAddrs;
        let host = url.split("://").nth(1).and_then(|r| r.split('/').next())
            .map(|h| h.split(':').next().unwrap_or(h).to_string());
        if let Some(host) = host {
            if let Ok(addrs) = (host.as_str(), 443u16).to_socket_addrs() {
                let mut v6 = None; let mut v4 = None;
                for a in addrs {
                    let ip = a.ip();
                    let fake = matches!(ip, std::net::IpAddr::V4(v) if v.octets()[0] == 198 && (v.octets()[1] == 18 || v.octets()[1] == 19));
                    if fake { continue; }
                    if ip.is_ipv6() { if v6.is_none() { v6 = Some(a); } }
                    else if v4.is_none() { v4 = Some(a); }
                }
                if let Some(a) = v6.or(v4) { b = b.resolve(&host, a); }
            }
        }
    }
    if domestic {
        b = b.no_proxy();
    } else if !cfg.proxy.is_empty() {
        if let Ok(p) = reqwest::Proxy::all(&cfg.proxy) { b = b.proxy(p); }
    }
    b.build().unwrap_or_else(|_| reqwest::Client::new())
}

fn client_with(timeout: u64) -> reqwest::Client {
    let cfg = load_cfg();
    let mut b = reqwest::Client::builder().timeout(Duration::from_secs(timeout))
        .connect_timeout(Duration::from_secs(10));
    if !cfg.proxy.is_empty() {
        if let Ok(p) = reqwest::Proxy::all(&cfg.proxy) { b = b.proxy(p); }
    }
    b.build().unwrap_or_else(|_| reqwest::Client::new())
}

fn wrap(mirror: &str, url: &str) -> String {
    if mirror.is_empty() { url.to_string() } else { format!("{mirror}{url}") }
}

/// GitHub 加速镜像只对 GitHub 链接有意义：套在 hf-mirror/魔搭/HF 源上只会拼出错误地址
fn mirrorable(url: &str) -> bool {
    let host = url.split('/').nth(2).unwrap_or("");
    host == "github.com" || host.ends_with(".github.com") || host.ends_with("githubusercontent.com")
}

/// 落盘改名前的拒收检查：死镜像/停放域名常以 200 返回 HTML 页，曾把 1.7KB 网页当模型判「完成」
fn sniff_reject(path: &std::path::Path, expect_total: u64) -> Option<String> {
    use std::io::Read;
    let size = match std::fs::metadata(path) { Ok(m) => m.len(), Err(_) => return Some("下载文件不存在".into()) };
    if size == 0 { return Some("下载文件为空".into()); }
    let Ok(mut f) = std::fs::File::open(path) else { return None };
    let mut buf = [0u8; 640];
    let Ok(n) = f.read(&mut buf) else { return None };
    let head = String::from_utf8_lossy(&buf[..n]).to_lowercase();
    let t = head.trim_start();
    if t.starts_with("<!doctype html") || t.starts_with("<html") || t.starts_with("<head")
        || (t.starts_with("<?xml") && size < 64 * 1024) {
        return Some("收到的内容是网页/错误页，不是模型文件（源失效或被劫持）".into());
    }
    if expect_total == 0 && size < 1024 { return Some("收到的内容过小，疑似不是文件".into()); }
    None
}

/// 直连不通时逐个探测本地代理口能否拉通这个 URL（Clash 常见混合端口）；返回第一个可用的
async fn probe_proxies(url: &str) -> Option<String> {
    let cfgp = load_cfg().proxy;
    let mut cands: Vec<String> = vec![];
    if !cfgp.is_empty() { cands.push(cfgp); }
    for p in ["http://127.0.0.1:7890", "http://127.0.0.1:7897", "http://127.0.0.1:10809",
              "http://127.0.0.1:1080", "http://127.0.0.1:8118"] {
        if !cands.iter().any(|x| x == p) { cands.push(p.to_string()); }
    }
    for px in cands {
        let out = tokio::process::Command::new("curl")
            .args(["-x", &px, "-L", "-r", "0-0", "--max-time", "12", "-s",
                   "-o", "/dev/null", "-w", "%{http_code}", url])
            .output().await;
        if let Ok(o) = out {
            let code = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if o.status.success() && (code == "200" || code == "206") { return Some(px); }
        }
    }
    None
}

/// 经代理探一次 Range 拿文件总大小（直连链路不通时 total 一直是 0，界面没法显示进度）
async fn probe_total_via(proxy: &str, url: &str) -> u64 {
    let out = match tokio::process::Command::new("curl")
        .args(["-x", proxy, "-L", "-r", "0-0", "--max-time", "12", "-s", "-D", "-",
               "-o", "/dev/null", url])
        .output().await { Ok(o) => o, Err(_) => return 0 };
    let head = String::from_utf8_lossy(&out.stdout).to_lowercase();
    for line in head.lines() {
        let l = line.trim();
        if l.starts_with("content-range:") {
            if let Some(t) = l.rsplit('/').next().and_then(|x| x.trim().parse::<u64>().ok()) { return t; }
        }
    }
    0
}

/// 每个镜像拉 2 MB 测吞吐（5 s 超时），返回 MB/s
async fn probe_one(client: &reqwest::Client, mirror: &str, url: &str) -> f64 {
    let u = wrap(mirror, url);
    let t0 = std::time::Instant::now();
    let resp = client.get(&u).header("Range", "bytes=0-2097151")
        .header("User-Agent", "MoeStrata/0.2").send().await;
    let Ok(r) = resp else { return 0.0 };
    if !r.status().is_success() { return 0.0; }
    // 停放的死域名会对任意路径 200 回一小段 HTML；按「响应是二进制 + 拿够字节」双门槛剔除
    let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
    if ct.contains("text/html") || ct.contains("application/json") || ct.contains("text/plain") { return 0.0; }
    let mut got: u64 = 0;
    let mut stream = r.bytes_stream();
    use futures_util::StreamExt;
    while let Some(Ok(b)) = stream.next().await {
        got += b.len() as u64;
        if got >= 2 * 1024 * 1024 { break; }
    }
    if got < 512 * 1024 { return 0.0; }
    let secs = t0.elapsed().as_secs_f64().max(0.01);
    (got as f64 / 1_048_576.0) / secs
}

pub async fn probe_stream(url: &str, tx: tokio::sync::mpsc::Sender<Value>) {
    let cfg = load_cfg();
    let mut tasks = vec![];
    for m in cfg.mirrors.clone() {
        let u = url.to_string();
        tasks.push(tokio::spawn(async move {
            let client = client_with(6);
            let v = probe_one(&client, &m, &u).await;
            (m, v)
        }));
    }
    for t in tasks {
        if let Ok((m, v)) = t.await {
            let label = if m.is_empty() { "直连 GitHub".to_string() } else { m.clone() };
            let _ = tx.send(json!({"mirror": m, "label": label, "mbps": v})).await;
        }
    }
    let _ = tx.send(json!({"done": true})).await;
}

pub async fn probe(url: &str) -> Vec<Value> {
    let cfg = load_cfg();
    let client = client_with(8);
    let mut out = vec![];
    for m in &cfg.mirrors {
        let mbps = probe_one(&client, m, url).await;
        out.push(json!({"mirror": m, "label": if m.is_empty() { "直连 GitHub".to_string() } else { m.clone() }, "mbps": mbps}));
    }
    out.sort_by(|a, b| b["mbps"].as_f64().unwrap_or(0.0).partial_cmp(&a["mbps"].as_f64().unwrap_or(0.0)).unwrap());
    out
}

static MIRROR_CACHE: std::sync::OnceLock<tokio::sync::Mutex<HashMap<String, (String, std::time::Instant)>>> = std::sync::OnceLock::new();

fn cache() -> &'static tokio::sync::Mutex<HashMap<String, (String, std::time::Instant)>> {
    MIRROR_CACHE.get_or_init(|| tokio::sync::Mutex::new(HashMap::new()))
}

async fn best_mirror(url: &str, cfg: &Cfg) -> String {
    if !cfg.auto { return if mirrorable(url) { cfg.mirror.clone() } else { String::new() }; }
    // hf-mirror/魔搭/HF 等源套 GitHub 代理只会拿到错误页，一律直连
    if !mirrorable(url) { return String::new(); }
    let host = url.split('/').nth(2).unwrap_or("github.com").to_string();
    {
        let c = cache().lock().await;
        if let Some((m, t)) = c.get(&host) {
            if t.elapsed().as_secs() < 600 { return m.clone(); }
        }
    }
    // 并行测速，每个最多 3 s；比串行快一个数量级
    let mut tasks = vec![];
    for m in cfg.mirrors.clone() {
        let url = url.to_string();
        tasks.push(tokio::spawn(async move {
            let client = client_with(3);
            let v = probe_one(&client, &m, &url).await;
            (m, v)
        }));
    }
    let mut best = String::new();
    let mut best_v = 0.0;
    for t in tasks {
        if let Ok((m, v)) = t.await {
            if v > best_v { best_v = v; best = m; }
        }
    }
    let mut c = cache().lock().await;
    c.insert(host, (best.clone(), std::time::Instant::now()));
    best
}

fn update<F: FnOnce(&mut Job)>(jobs: &Jobs, id: &str, f: F) {
    if let Ok(mut m) = jobs.try_lock() { if let Some(j) = m.get_mut(id) { f(j); } }
}

/// systemd KillMode=process 只杀主进程：服务重启会留下孤儿下载 curl 继续写 part 文件。
/// worker curl 都带 MoeStrata-download UA 指纹，启动/重新拉起前按指纹回收。
pub fn reap_stale_dl_procs() {
    let _ = std::process::Command::new("pkill").args(["-f", "MoeStrata-download"]).status();
}

pub async fn start(jobs: Jobs, engine: String, name_raw: String, url: String) -> String {
    let dir = engine_dir().join(&engine);
    start_at(jobs, engine, name_raw, url, dir, None).await
}

/// 指定落盘目录下载：name_raw 可含子目录（会保留），dest_dir 可以是模型目录。
pub async fn start_at(jobs: Jobs, engine: String, name_raw: String, url: String, dest_dir: PathBuf, display: Option<String>) -> String {
    let rel = name_raw.trim_start_matches('/').to_string();
    let name = display.unwrap_or_else(|| rel.replace('/', " · "));
    let dir0 = dest_dir.clone();
    let _ = std::fs::create_dir_all(&dir0);
    let id = format!("{}-{}", engine, rel.replace(['/', '\\', ' '], "_"));
    {
        let mut map = jobs.lock().await;
        if let Some(j) = map.get(&id) { if j.state == "running" { return id; } }
        let proxy_on = !load_cfg().proxy.is_empty();
        map.insert(id.clone(), Job { id: id.clone(), engine: engine.clone(), name: name.clone(),
            url: url.clone(), total: 0, done: 0, state: "running".into(), say: "选择最快镜像…".into(),
            path: String::new(), speed_bps: 0.0, eta_s: 0.0, mirror: String::new(), proxy: proxy_on,
            chunks_done: 0, chunks_total: 0, rel: rel.clone(), dest: dir0.to_string_lossy().to_string(), live: true,
            cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)) });
    }
    let jobs2 = jobs.clone();
    let id2 = id.clone();
    tokio::spawn(async move {
        let dir = dest_dir;
        let _ = tokio::fs::create_dir_all(&dir).await;
        let dst = dir.join(&rel);
        if let Some(p) = dst.parent() { let _ = tokio::fs::create_dir_all(p).await; }
        let part = PathBuf::from(format!("{}.part", dst.display()));
        let meta = PathBuf::from(format!("{}.part.json", dst.display()));
        let cfg = load_cfg();
        let mirror = best_mirror(&url, &cfg).await;
        let real = wrap(&mirror, &url);
        update(&jobs2, &id2, |j| { j.mirror = if mirror.is_empty() { "直连".into() } else { mirror.clone() }; j.say = format!("镜像 {} · {} 连接", if mirror.is_empty(){"直连"}else{"加速"}, cfg.threads); });

        let cli = client_for(&url, 120);

        // 续传记录里的总大小优先：换源/HEAD 不给长度时也能按分块续传
        let meta_total = std::fs::read_to_string(&meta).ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v["total"].as_u64()).unwrap_or(0);

        // 国内/HF 源的 HEAD 常被重定向卡住（hf-mirror 308 到 huggingface.co 再不通），跳过 HEAD 直接 Range GET 探大小
        let domestic = url.contains("modelscope.cn") || url.contains("hf-mirror.com") || url.contains("huggingface.co");
        let head = if domestic { None } else {
            tokio::time::timeout(Duration::from_secs(10),
                cli.head(&real).header("User-Agent", "MoeStrata/0.2").send()).await.ok().and_then(|r| r.ok())
        };
        let (mut total, mut ranges) = match head {
            Some(h) => {
                let len = h.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
                let ar = h.headers().get("accept-ranges").and_then(|v| v.to_str().ok()).unwrap_or("").contains("bytes");
                (len, ar)
            }
            None => (0, false),
        };
        // HEAD 不给长度时用 Range GET 拿总大小（魔搭 CDN 常见）
        if total == 0 {
            if let Ok(r) = cli.get(&real).header("Range", "bytes=0-0")
                .header("User-Agent", "MoeStrata/0.2").send().await {
                if r.status() == reqwest::StatusCode::PARTIAL_CONTENT {
                    if let Some(t) = r.headers().get("content-range").and_then(|v| v.to_str().ok())
                        .and_then(|v| v.rsplit('/').next().and_then(|x| x.parse::<u64>().ok())) {
                        total = t; ranges = true;
                    }
                }
            }
        }
        if total == 0 && meta_total > 0 { total = meta_total; ranges = true; }
        if meta_total > 0 && total > 0 && total != meta_total {
            // 换到了不同大小的文件，旧分块作废
            let _ = std::fs::remove_file(&meta);
            let _ = std::fs::remove_file(&part);
        }
        update(&jobs2, &id2, |j| j.total = total);

        // 国内/HF 源走系统 curl：Clash TUN 会把 reqwest 的域名解析成 198.18 假 IP 走代理，
        // curl 的 happy-eyeballs 会优先直连 IPv6，实测魔搭 10–17 MB/s；断点续传不依赖提前拿到 total
        if domestic {
            let t_budget = std::time::Instant::now();
            let mut attempts = 0u32;
            let mut proxy_arg: Option<String> = None;
            // 连续零增长的拉取次数：中途断流（已下一大半后链路挂掉）也要能触发代理回退
            let mut stale = 0u32;
            loop {
                attempts += 1;
                let attempt_start_len = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                // 上一代服务可能留有写同一个 part 的孤儿 curl（KillMode=process 不杀子进程）：按 part 路径精确回收
                {
                    let part_path = part.to_string_lossy().to_string();
                    // 锚定 ^curl：只命中下载子进程本身，避免 pkill -f 误伤命令行里出现过该路径的无关进程
                    let pat = format!("^curl .*-o {part_path}");
                    let _ = std::process::Command::new("pkill").args(["-f", &pat]).status();
                }
                let args = vec![
                    "-L".to_string(), "--fail".to_string(), "--retry".to_string(), "8".to_string(),
                    "--retry-delay".to_string(), "2".to_string(), "--connect-timeout".to_string(), "15".to_string(),
                    "--speed-time".to_string(), "45".to_string(), "--speed-limit".to_string(), "1024".to_string(),
                    "-A".to_string(), "MoeStrata-download".to_string(),
                    "-C".to_string(), "-".to_string(), "-o".to_string(), part.to_string_lossy().to_string(),
                    real.to_string(),
                ];
                let args: Vec<String> = match &proxy_arg {
                    Some(px) => { let mut v = args.clone(); v.insert(1, px.clone()); v.insert(1, "--proxy".to_string()); v }
                    None => args,
                };
                let mut child = match tokio::process::Command::new("curl").args(&args).spawn() {
                    Ok(c) => c,
                    Err(_) => {
                        update(&jobs2, &id2, |j| { j.state="failed".into(); j.say="系统没有 curl".into(); });
                        return;
                    }
                };
                let mut last = std::time::Instant::now();
                let mut last_len = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                let mut exit: Option<std::process::ExitStatus> = None;
                loop {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                    let st = jobs2.lock().await.get(&id2).map(|j| j.state.clone()).unwrap_or_default();
                    if st == "cancelled" || st == "paused" {
                        let _ = child.kill().await;
                        let _ = child.wait().await;
                        // 这个分支退出后没有存活 worker：必须 live=false，让「继续」走重新拉起路径，
                        // 否则 resume 只翻状态、进度永远冻结
                        if st == "paused" { update(&jobs2, &id2, |j| { j.say="已暂停（可继续）".into(); j.live=false; j.speed_bps=0.0; }); }
                        return;
                    }
                    let len = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                    let dt = last.elapsed().as_secs_f64().max(0.1);
                    let sp = (len.saturating_sub(last_len)) as f64 / dt;
                    last = std::time::Instant::now(); last_len = len;
                    update(&jobs2, &id2, |j| {
                        j.done = len; j.speed_bps = sp;
                        j.eta_s = if sp > 1.0 && total > len { (total - len) as f64 / sp } else { 0.0 };
                        // 断流重试后又跑起来了：把过期的「源暂时不通」提示换掉，不误导用户
                        if sp > 65536.0 && (j.say.starts_with("源暂时不通") || j.say.starts_with("直连不通")) {
                            j.say = if j.proxy { "已走代理续传".to_string() } else { "直连恢复，继续下载".to_string() };
                        }
                    });
                    if let Ok(Some(st)) = child.try_wait() { exit = Some(st); break; }
                }
                if exit.is_none() { exit = child.wait().await.ok(); }
                let len = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                // curl 退出码 0 = 正常结束；33 = -C - 发现文件已完整
                let code = exit.map(|s| s.code().unwrap_or(-1)).unwrap_or(-1);
                let complete = (total > 0 && len >= total) || (total == 0 && (code == 0 || code == 33));
                if complete {
                    if let Some(why) = sniff_reject(&part, total) {
                        let _ = std::fs::remove_file(&part);
                        update(&jobs2, &id2, |j| { j.state="failed".into(); j.speed_bps = 0.0;
                            j.say = format!("{why}，已拒收；请重试或换源"); });
                        return;
                    }
                    let _ = tokio::fs::rename(&part, &dst).await;
                    update(&jobs2, &id2, |j| { j.done = total.max(len); j.state="done".into(); j.path = dst.display().to_string();
                        j.say = "完成（curl 直连）".into(); j.speed_bps = 0.0; j.eta_s = 0.0; });
                    return;
                }
                let st = jobs2.lock().await.get(&id2).map(|j| j.state.clone()).unwrap_or_default();
                if st == "cancelled" || st == "paused" { return; }
                stale = if len == attempt_start_len { stale + 1 } else { 0 };
                // 跨境链路（hf-mirror→HF）常整段不通：按时间预算持续自动重试，链路恢复即自动续传
                if t_budget.elapsed() > Duration::from_secs(4 * 3600) {
                    update(&jobs2, &id2, |j| { j.state="failed".into();
                        j.say = if total > 0 {
                            format!("网络中断超 4 小时（{:.1}/{:.1} GiB），已保留断点；点「重试续传」继续", len as f64/1073741824.0, total as f64/1073741824.0)
                        } else {
                            format!("网络中断超 4 小时（已下 {:.1} GiB），已保留断点；点「重试续传」继续", len as f64/1073741824.0)
                        }; });
                    return;
                }
                let back = (3 * attempts as u64).min(90);
                update(&jobs2, &id2, |j| {
                    j.say = format!("源暂时不通，已自动重试 {} 次（等待 {} 分 {} 秒），保留 {:.2} GiB，{} 秒后继续重试",
                        attempts, t_budget.elapsed().as_secs()/60, t_budget.elapsed().as_secs()%60,
                        len as f64/1073741824.0, back);
                });
                // 直连断/中途断流：连续两次零增长就探测本地代理口，找到能拉通的走代理续传
                if stale >= 2 && proxy_arg.is_none() {
                    update(&jobs2, &id2, |j| { j.say = "直连不通，正在探测本地代理（Clash 等）能否拉通该源…".into(); });
                    if let Some(px) = probe_proxies(&url).await {
                        proxy_arg = Some(px.clone());
                        let t = if total == 0 { probe_total_via(&px, &url).await } else { 0 };
                        update(&jobs2, &id2, |j| { j.proxy = true;
                            if t > 0 { j.total = t; }
                            j.say = format!("直连不通，已自动改走代理 {}", px); });
                        stale = 0;
                        if t > 0 { continue; }
                    }
                }
                tokio::time::sleep(Duration::from_secs(back)).await;
            }
        }

        // 单连接流式（无断点记录且不支持 Range 或很小）
        if meta_total == 0 && (total == 0 || !ranges || total < 8 * 1024 * 1024) {
            let res = cli.get(&real).header("User-Agent", "MoeStrata/0.2").send().await;
            let Ok(r) = res else {
                update(&jobs2, &id2, |j| { j.state="failed".into(); j.say="连接失败".into(); });
                return;
            };
            // 镜像挂了/域名被停放时会以 200 返回网页；先验状态码与内容类型，别把网页写成模型
            let status = r.status();
            let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
            if !status.is_success() {
                update(&jobs2, &id2, |j| { j.state="failed".into(); j.say = format!("源返回 HTTP {}，请重试或换源", status.as_u16()); });
                return;
            }
            if ct.contains("text/html") || ct.contains("application/json") {
                update(&jobs2, &id2, |j| { j.state="failed".into(); j.say="源返回的是网页/错误页而非文件，请换源或重试".into(); });
                return;
            }
            let Ok(mut f) = tokio::fs::File::create(&part).await else { return; };
            use tokio::io::AsyncWriteExt;
            let mut stream = r.bytes_stream();
            use futures_util::StreamExt;
            let counter = AtomicU64::new(0);
            let mut last = std::time::Instant::now();
            let mut last_pos: u64 = 0;
            while let Some(Ok(b)) = stream.next().await {
                loop {
                    let st = jobs2.lock().await.get(&id2).map(|j| j.state.clone()).unwrap_or_default();
                    if st == "cancelled" { break; }
                    if st != "paused" { break; }
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
                if jobs2.lock().await.get(&id2).map(|j| j.state == "cancelled").unwrap_or(false) { break; }
                if f.write_all(&b).await.is_err() { break; }
                let n = counter.fetch_add(b.len() as u64, Ordering::Relaxed) + b.len() as u64;
                if last.elapsed().as_millis() > 500 {
                    let dt = last.elapsed().as_secs_f64();
                    let sp = (n - last_pos) as f64 / dt;
                    last = std::time::Instant::now(); last_pos = n;
                    update(&jobs2, &id2, |j| { j.done = n; j.speed_bps = sp; j.eta_s = if sp > 1.0 && j.total > n { (j.total - n) as f64 / sp } else { 0.0 }; });
                }
            }
            let _ = f.flush().await;
            drop(f);
            let written = counter.load(Ordering::Relaxed);
            update(&jobs2, &id2, |j| { j.done = written; });
            if total > 0 && written < total {
                update(&jobs2, &id2, |j| { j.state="failed".into();
                    j.say = format!("连接提前结束（{:.1}/{:.1} GiB），已保留断点", written as f64/1073741824.0, total as f64/1073741824.0); });
                return;
            }
            if let Some(why) = sniff_reject(&part, total) {
                let _ = std::fs::remove_file(&part);
                update(&jobs2, &id2, |j| { j.state="failed".into(); j.speed_bps = 0.0;
                    j.say = format!("{why}，已拒收；请重试或换源"); });
                return;
            }
            let _ = tokio::fs::rename(&part, &dst).await;
            update(&jobs2, &id2, |j| { j.done = j.total.max(j.done); if j.state != "cancelled" { j.state="done".into(); } j.say="完成".into(); j.path = dst.display().to_string(); });
            return;
        }

        // 多连接分段
        let chunk = (cfg.chunk_mb.max(1) * 1024 * 1024) as u64;
        let nchunks = (total + chunk - 1) / chunk;
        let threads = cfg.threads.clamp(1, 16);
        // 断点续传：读已有 meta
        let mut done_mask: Vec<bool> = vec![false; nchunks as usize];
        if let Ok(t) = std::fs::read_to_string(&meta) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
                if v["total"].as_u64() == Some(total) {
                    if let Some(arr) = v["done"].as_array() {
                        for (i, b) in arr.iter().enumerate() {
                            if i < done_mask.len() { done_mask[i] = b.as_bool().unwrap_or(false); }
                        }
                    }
                }
            }
        }
        let file = std::fs::OpenOptions::new().create(true).write(true).read(true).open(&part).ok();
        let Some(file) = file else {
            update(&jobs2, &id2, |j| { j.state="failed".into(); j.say="建文件失败".into(); });
            return;
        };
        let _ = file.set_len(total);
        let file = Arc::new(file);
        let done_bytes = Arc::new(AtomicU64::new(0));
        let base_done: u64 = done_mask.iter().enumerate().filter(|(_,d)| **d)
            .map(|(i,_)| { let st = i as u64 * chunk; (total - st).min(chunk) }).sum();
        done_bytes.store(base_done, Ordering::Relaxed);
        update(&jobs2, &id2, |j| { j.done = base_done; j.chunks_total = nchunks; j.chunks_done = done_mask.iter().filter(|x| **x).count() as u64; });

        // 进度线程
        {
            let jobs3 = jobs2.clone(); let id3 = id2.clone();
            let db = done_bytes.clone();
            tokio::spawn(async move {
                let mut last = std::time::Instant::now(); let mut last_pos = db.load(Ordering::Relaxed);
                loop {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    let cur = db.load(Ordering::Relaxed);
                    let dt = last.elapsed().as_secs_f64();
                    let sp = (cur - last_pos) as f64 / dt.max(0.01);
                    last = std::time::Instant::now(); last_pos = cur;
                    let mut finished = false;
                    update(&jobs3, &id3, |j| {
                        j.done = cur; j.speed_bps = sp;
                        j.eta_s = if sp > 1.0 && j.total > cur { (j.total - cur) as f64 / sp } else { 0.0 };
                        if j.state != "running" { finished = true; }
                    });
                    if finished { break; }
                }
            });
        }

        // 并发拉取
        let files = file.clone(); let db = done_bytes.clone();
        let jobs4 = jobs2.clone(); let id4 = id2.clone();
        let real2 = real.clone(); let orig2 = url.clone(); let cli2 = cli.clone();
        let mask = Arc::new(tokio::sync::Mutex::new(done_mask.clone()));
        let sem = Arc::new(tokio::sync::Semaphore::new(threads));
        let mut tasks = vec![];
        for i in 0..nchunks {
            if done_mask[i as usize] { continue; }
            let meta4 = meta.clone();
            let (files, db, jobs4, id4, real2, orig2, cli2, mask, meta4) =
                (files.clone(), db.clone(), jobs4.clone(), id4.clone(), real2.clone(), orig2.clone(), cli2.clone(), mask.clone(), meta4);
            let sem2 = sem.clone();
            tasks.push(tokio::spawn(async move {
                let _permit = sem2.acquire().await.ok()?;
                let start = i * chunk; let en = (start + chunk - 1).min(total - 1);
                let mut off = start;
                let mut attempt = 0;
                loop {
                    // 代理源失败时交替回退直连，避免某条镜像整体挂掉就判定下载失败
                    let try_url = if attempt % 2 == 1 { &orig2 } else { &real2 };
                    let r = cli2.get(try_url).header("Range", format!("bytes={off}-{en}"))
                        .header("User-Agent", "MoeStrata/0.2").send().await;
                    match r {
                        Ok(resp) if resp.status().is_success() || resp.status() == reqwest::StatusCode::PARTIAL_CONTENT => {
                            use futures_util::StreamExt;
                            let mut stream = resp.bytes_stream();
                            let mut ok = true;
                            loop {
                                let state = { jobs4.lock().await.get(&id4).map(|j| j.state.clone()).unwrap_or_default() };
                                if state == "cancelled" { return None; }
                                if state == "paused" {
                                    tokio::time::sleep(Duration::from_millis(300)).await;
                                    continue;
                                }
                                // 15 秒没有新数据：断开这个分块，按已有偏移重新 Range 接上
                                let nxt = tokio::time::timeout(Duration::from_secs(15), stream.next()).await;
                                let b = match nxt {
                                    Ok(Some(Ok(b))) => b,
                                    _ => { ok = false; break; }
                                };
                                if crate::write_at(&files, &b, off).is_err() { ok = false; break; }
                                off += b.len() as u64;
                                db.fetch_add(b.len() as u64, Ordering::Relaxed);
                            }
                            if ok && off >= en + 1 {
                                {
                                    let mut m = mask.lock().await;
                                    m[i as usize] = true;
                                    // 每完成一块就落盘，服务重启/暂停后还能续传
                                    let _ = std::fs::write(&meta4, json!({"total": total, "done": *m}).to_string());
                                    update(&jobs4, &id4, |j| j.chunks_done += 1);
                                }
                                return Some(());
                            }
                        }
                        _ => {}
                    }
                    attempt += 1;
                    if attempt >= 8 { break; }
                    tokio::time::sleep(Duration::from_millis(800 * attempt as u64)).await;
                }
                None
            }));
        }
        let mut all_ok = true;
        for t in tasks { if t.await.ok().flatten().is_none() { all_ok = false; } }
        let maskv = mask.lock().await.clone();
        let _ = std::fs::write(&meta, json!({"total": total, "done": maskv}).to_string());
        let ok_all = maskv.iter().all(|x| *x);
        let avg = done_bytes.load(Ordering::Relaxed) as f64 / 1_048_576.0;
        if ok_all && sniff_reject(&part, total).is_none() {
            let _ = std::fs::rename(&part, &dst);
            let _ = std::fs::remove_file(&meta);
            update(&jobs2, &id2, |j| { j.done = total; j.state="done".into(); j.path = dst.display().to_string();
                j.say = format!("完成 · {avg:.1} MiB · 镜像 {}", if mirror.is_empty(){"直连"}else{mirror.as_str()}); j.eta_s = 0.0; });
        } else {
            // 分段模式整体失败：自动切单连接整包下载（curl -L 处理 302 和断点），不让用户手动重试
            update(&jobs2, &id2, |j| { j.state="running".into();
                j.say = format!("分段失败（{}/{} 块），自动切换单连接重试…", maskv.iter().filter(|x|**x).count(), maskv.len()); });
            let fb = PathBuf::from(format!("{}.fallback", part.display()));
            let _ = std::fs::remove_file(&fb);
            let mut ok = false;
            for target in [&real, &url] {
                let st = tokio::process::Command::new("curl")
                    .args(["-L", "--fail", "--retry", "8", "--retry-delay", "2", "--connect-timeout", "15",
                           "-A", "MoeStrata/0.2", "-o"]).arg(&fb).arg(target.as_str())
                    .status().await;
                let size = std::fs::metadata(&fb).map(|m| m.len()).unwrap_or(0);
                if st.map(|s| s.success()).unwrap_or(false) && (total == 0 || size == total)
                    && sniff_reject(&fb, total).is_none() { ok = true; break; }
                let _ = std::fs::remove_file(&fb);
            }
            if ok {
                let _ = std::fs::rename(&fb, &dst);
                let _ = std::fs::remove_file(&part);
                let _ = std::fs::remove_file(&meta);
                update(&jobs2, &id2, |j| { j.done = total; j.state="done".into(); j.path = dst.display().to_string();
                    j.say = "完成 · 单连接重试成功".to_string(); j.eta_s = 0.0; });
            } else {
                let _ = std::fs::remove_file(&fb);
                update(&jobs2, &id2, |j| { j.state="failed".into();
                    j.say = format!("下载失败（{}/{} 块），单连接重试也未成功", maskv.iter().filter(|x|**x).count(), maskv.len()); });
            }
        }
        let _ = all_ok;
    });
    id
}

pub fn view(jobs: &HashMap<String, Job>) -> Value {
    json!({ "jobs": jobs.values().cloned().collect::<Vec<_>>() })
}


pub fn remove(jobs: &mut HashMap<String, Job>, id: &str, purge: bool) -> Value {
    let Some(j) = jobs.remove(id) else { return json!({"ok": false, "say": "没有这个记录"}) };
    let mut deleted = vec![];
    if purge {
        let mut cands: Vec<PathBuf> = vec![];
        if !j.path.is_empty() {
            let p = PathBuf::from(&j.path);
            cands.push(PathBuf::from(format!("{}.part", p.display())));
            cands.push(PathBuf::from(format!("{}.part.json", p.display())));
            cands.insert(0, p);
        } else {
            let dir = engine_dir().join(&j.engine);
            cands.push(dir.join(&j.name));
            cands.push(dir.join(format!("{}.part", j.name)));
            cands.push(dir.join(format!("{}.part.json", j.name)));
        }
        for x in cands {
            if x.exists() {
                if std::fs::remove_file(&x).is_ok() { deleted.push(x.display().to_string()); }
            }
        }
    }
    json!({"ok": true, "purged": purge, "deleted": deleted})
}
