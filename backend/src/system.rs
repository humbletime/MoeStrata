//! 硬件体检：CPU / GPU（型号、驱动、PCIe 代数×通道）/ 内存（容量、条数、频率、DDR）/
//! 虚拟内存 / swap / zram / 磁盘 / 统一内存。全部只读命令，跨平台尽力而为。

use serde_json::{json, Value};
use std::process::Command;

fn sh(cmd: &str) -> String {
    Command::new("sh").arg("-c").arg(cmd).output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn cpu_info() -> Value {
    let name = std::fs::read_to_string("/proc/cpuinfo").ok()
        .and_then(|t| t.lines().find(|l| l.starts_with("model name")).map(|l| l.split(':').nth(1).unwrap_or("").trim().to_string()))
        .unwrap_or_else(|| sh("sysctl -n machdep.cpu.brand_string").trim().to_string());
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    let phys = sh("lscpu -p=Core,Socket 2>/dev/null | grep -v '^#' | sort -u | wc -l").trim().parse::<u64>().unwrap_or(0);
    json!({"model": name, "threads": cores, "physical_cores": phys, "arch": std::env::consts::ARCH})
}

fn gpu_info() -> Value {
    let mut out = vec![];
    // NVIDIA
    let smi = sh("nvidia-smi --query-gpu=index,name,driver_version,memory.total,memory.used,pcie.link.gen.current,pcie.link.width.current,pcie.link.gen.max,pcie.link.width.max --format=csv,noheader,nounits 2>/dev/null");
    for line in smi.lines() {
        let p: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if p.len() >= 9 {
            out.push(json!({
                "vendor": "nvidia", "index": p[0].parse::<u64>().unwrap_or(0), "name": p[1],
                "driver": p[2], "vram_mib": p[3].parse::<u64>().unwrap_or(0),
                "used_mib": p[4].parse::<u64>().unwrap_or(0),
                "pcie": format!("{}.0 x{}（最大 {}.0 x{}）", p[5], p[6], p[7], p[8]),
            }));
        }
    }
    // Apple / AMD 兜底
    if out.is_empty() {
        let mac = sh("system_profiler SPDisplaysDataType 2>/dev/null | head -40");
        if mac.contains("Chipset Model") || mac.contains("Chip") {
            out.push(json!({"vendor": "apple", "name": mac.lines().find(|l| l.contains("Chip")).unwrap_or("Apple GPU").trim(),
                "unified_memory": true, "raw": mac.lines().take(6).collect::<Vec<_>>().join(" | ")}));
        }
    }
    if out.is_empty() {
        let lspci = sh("lspci 2>/dev/null | grep -Ei 'vga|3d|display'");
        for line in lspci.lines() {
            out.push(json!({"vendor": "other", "name": line.trim()}));
        }
    }
    json!(out)
}

fn parse_dmi_memory(text: &str) -> Vec<Value> {
    let mut sticks = vec![];
    let mut cur: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut in_dev = false;
    let flush = |cur: &mut std::collections::HashMap<String, String>, sticks: &mut Vec<Value>| {
        if cur.get("Size").map(|v| !v.contains("No Module")).unwrap_or(false) {
            sticks.push(json!({
                "size": cur.get("Size").cloned().unwrap_or_default(),
                "type": cur.get("Type").cloned().unwrap_or_default(),
                "speed": cur.get("Speed").cloned().unwrap_or_default(),
                "configured_speed": cur.get("Configured Memory Speed").cloned().unwrap_or_default(),
                "manufacturer": cur.get("Manufacturer").cloned().unwrap_or_default(),
                "part": cur.get("Part Number").cloned().unwrap_or_default(),
                "form": cur.get("Form Factor").cloned().unwrap_or_default(),
            }));
        }
        cur.clear();
    };
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with("Memory Device") {
            if in_dev { flush(&mut cur, &mut sticks); }
            in_dev = true;
            continue;
        }
        if !in_dev { continue; }
        if l.starts_with("Handle ") || l.starts_with("Physical Memory Array") {
            flush(&mut cur, &mut sticks);
            in_dev = false;
            continue;
        }
        if let Some((k, v)) = l.split_once(':') {
            cur.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    if in_dev { flush(&mut cur, &mut sticks); }
    sticks
}

pub fn dmidecode_with_password(password: &str) -> Value {
    use std::io::Write;
    let mut child = match Command::new("sudo")
        .args(["-S", "-p", "", "dmidecode", "-t", "memory"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => return json!({"ok": false, "say": format!("启动 sudo 失败：{e}")}),
    };
    if let Some(mut si) = child.stdin.take() {
        let _ = si.write_all(format!("{password}\n").as_bytes());
        let _ = si.flush();
    }
    let out = match child.wait_with_output() {
        Ok(o) => o,
        Err(e) => return json!({"ok": false, "say": format!("等待 sudo 失败：{e}")}),
    };
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).to_lowercase();
        let say = if err.contains("incorrect password") || err.contains("sorry") || err.contains("authentication failed") {
            "密码不对".to_string()
        } else if err.contains("not in the sudoers") {
            "这个用户不在 sudoers 里".to_string()
        } else {
            format!("sudo 失败：{}", String::from_utf8_lossy(&out.stderr).trim())
        };
        return json!({"ok": false, "say": say});
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let sticks = parse_dmi_memory(&text);
    json!({"ok": !sticks.is_empty(), "sticks": sticks,
           "say": if sticks.is_empty() { "dmidecode 没解析到内存条" } else { "" }})
}

fn dmidecode_text() -> String {
    // 先试无权限；失败再走 pkexec（会弹系统授权窗口，由 polkit 处理密码）
    let plain = sh("dmidecode -t memory 2>/dev/null");
    if plain.contains("Memory Device") { return plain; }
    // pkexec 的授权窗口由桌面 polkit 代理弹，必须带上会话总线/显示环境
    let mut cmd = Command::new("pkexec");
    cmd.args(["dmidecode", "-t", "memory"]);
    for (k, v) in [
        ("DISPLAY", std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into())),
        ("WAYLAND_DISPLAY", std::env::var("WAYLAND_DISPLAY").unwrap_or_default()),
        ("DBUS_SESSION_BUS_ADDRESS", std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_else(|_| "unix:path=/run/user/1000/bus".into())),
        ("XAUTHORITY", std::env::var("XAUTHORITY").unwrap_or_default()),
    ] {
        if !v.is_empty() { cmd.env(k, v); }
    }
    let out = cmd.output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => String::new(),
    }
}

pub fn memory_detail() -> Value {
    // 优先：免密 sudo（用户执行过一次 setup-perms.sh 后永久可用）
    // 其次：直接 dmidecode；都不行才提示需要权限。
    let text = dmidecode_text();
    let sticks = parse_dmi_memory(&text);
    if sticks.is_empty() {
        return json!({"ok": false, "need_auth": true,
            "say": "读取内存条型号/频率需要管理员权限（dmidecode 要读 /dev/mem）",
            "hint": "只需要授权一次：运行下面这条命令后，以后所有读取都不再问密码。",
            "setup_cmd": "sudo install -d -m 0755 /etc/sudoers.d && echo 'qianzhe ALL=(root) NOPASSWD: /usr/sbin/dmidecode -t memory' | sudo tee /etc/sudoers.d/moestrata-dmi >/dev/null && sudo chmod 0440 /etc/sudoers.d/moestrata-dmi"});
    }
    json!({"ok": true, "sticks": sticks})
}

fn ram_info() -> Value {
    let mut total_gib = 0u64;
    let mut avail_gib = 0u64;
    if let Ok(t) = std::fs::read_to_string("/proc/meminfo") {
        for l in t.lines() {
            if l.starts_with("MemTotal:") { total_gib = l.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) / 1048576; }
            if l.starts_with("MemAvailable:") { avail_gib = l.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) / 1048576; }
        }
    }
    if total_gib == 0 {
        let b = sh("sysctl -n hw.memsize").trim().parse::<u64>().unwrap_or(0);
        total_gib = b / 1024 / 1024 / 1024;
        avail_gib = total_gib;
    }
    // 无权限时也尽力：/sys 里的 DMI 表（部分机器可读）
    let mut sticks = vec![];
    let dmi = sh("dmidecode -t memory 2>/dev/null");
    if dmi.contains("Memory Device") { sticks = parse_dmi_memory(&dmi); }
    json!({"total_gib": total_gib, "available_gib": avail_gib, "sticks": sticks,
           "ddr": sticks.first().and_then(|s| s["type"].as_str()).unwrap_or(""),
           "unified": cfg!(target_os = "macos")})
}

fn swap_info() -> Value {
    let mut swap_total = 0u64;
    let mut swap_used = 0u64;
    let swaps = sh("cat /proc/swaps 2>/dev/null");
    let mut entries = vec![];
    for (i, line) in swaps.lines().enumerate() {
        if i == 0 { continue; }
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() >= 5 {
            let size = p[2].parse::<u64>().unwrap_or(0) * 1024;
            let used = p[3].parse::<u64>().unwrap_or(0) * 1024;
            swap_total += size;
            swap_used += used;
            entries.push(json!({"device": p[0], "type": p[1], "size_gib": size as f64 / 1024.0 / 1024.0 / 1024.0,
                                "used_gib": used as f64 / 1024.0 / 1024.0 / 1024.0}));
        }
    }
    // zram
    let mut zram = vec![];
    if let Ok(rd) = std::fs::read_dir("/sys/block") {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("zram") {
                let sz = std::fs::read_to_string(format!("/sys/block/{n}/disksize")).ok()
                    .and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
                zram.push(json!({"name": n, "size_gib": sz as f64 / 1024.0/1024.0/1024.0}));
            }
        }
    }
    json!({"swap_total_gib": swap_total as f64 / 1024.0/1024.0/1024.0,
           "swap_used_gib": swap_used as f64 / 1024.0/1024.0/1024.0,
           "entries": entries, "zram": zram})
}

fn disk_info() -> Value {
    let lsblk = sh("lsblk -d -b -o NAME,SIZE,MODEL,ROTA 2>/dev/null | tail -n +2");
    let mut disks = vec![];
    for line in lsblk.lines() {
        let mut it = line.split_whitespace();
        let (Some(name), Some(size)) = (it.next(), it.next()) else { continue };
        let rest: Vec<&str> = it.collect();
        let rota = rest.last().copied().unwrap_or("0");
        let model = rest[..rest.len().saturating_sub(1)].join(" ");
        disks.push(json!({"name": name, "size_gb": size.parse::<u64>().unwrap_or(0) as f64 / 1e9,
                          "model": model, "kind": if rota == "1" { "hdd" } else { "ssd" }}));
    }
    let df = sh("df -B1 --output=source,size,avail 2>/dev/null | tail -n +2 | head -12");
    let mut mounts = vec![];
    for line in df.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() >= 3 {
            mounts.push(json!({"dev": p[0], "size_gb": p[1].parse::<u64>().unwrap_or(0) as f64 / 1e9,
                               "avail_gb": p[2].parse::<u64>().unwrap_or(0) as f64 / 1e9}));
        }
    }
    json!({"disks": disks, "mounts": mounts})
}

fn os_info() -> Value {
    let rel = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let pretty = rel.lines().find(|l| l.starts_with("PRETTY_NAME=")).map(|l| l.split('=').nth(1).unwrap_or("").trim_matches('"').to_string())
        .unwrap_or_else(|| sh("sw_vers -productVersion 2>/dev/null").trim().to_string());
    let kernel = sh("uname -r").trim().to_string();
    json!({"os": std::env::consts::OS, "pretty": pretty, "kernel": kernel})
}

/// 廉价指纹：只读 /proc、nvidia-smi、lsblk，用来判断硬件有没有变。
fn fingerprint() -> String {
    let cpu = sh("grep -m1 'model name' /proc/cpuinfo | cut -d: -f2");
    let mem = sh("grep -m1 MemTotal /proc/meminfo");
    let gpu = sh("nvidia-smi --query-gpu=name,memory.total --format=csv,noheader 2>/dev/null");
    let disks = sh("lsblk -d -b -o NAME,SIZE,MODEL 2>/dev/null | tail -n +2");
    let swap = sh("grep -c swap /proc/swaps");
    let zram = sh("ls /sys/block 2>/dev/null | grep -c zram");
    format!("{cpu}|{mem}|{gpu}|{disks}|{swap}|{zram}").trim().to_string()
}

fn cache_path() -> std::path::PathBuf { crate::paths::config("system-cache.json") }

/// 带缓存的体检：指纹不变就直接回缓存（含上次授权读到的内存条），避免重复执行 nvidia-smi/dmidecode。
pub fn report_cached(force: bool) -> Value {
    let fp = fingerprint();
    if !force {
        if let Ok(txt) = std::fs::read_to_string(cache_path()) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                if v["fingerprint"].as_str() == Some(fp.as_str()) {
                    return json!({"cached": true, "since": v["ts"], "fingerprint": fp,
                                  "data": v["data"].clone()});
                }
            }
        }
    }
    let mut data = report();
    // 强制刷新时保留之前授权读到的内存条（否则每次体检都要重新授权）
    if let Ok(txt) = std::fs::read_to_string(cache_path()) {
        if let Ok(v) = serde_json::from_str::<Value>(&txt) {
            let old = &v["data"]["ram"]["sticks"];
            if data["ram"]["sticks"].as_array().map(|a| a.is_empty()).unwrap_or(true) {
                if old.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                    data["ram"]["sticks"] = old.clone();
                    let st = old.as_array().cloned().unwrap_or_default();
                    data["ram"]["ddr"] = st.first().and_then(|s| s["type"].as_str()).map(|x| json!(x)).unwrap_or(json!(""));
                }
            }
        }
    }
    let ts = data["ts"].clone();
    let _ = std::fs::create_dir_all(cache_path().parent().unwrap());
    let _ = std::fs::write(cache_path(), serde_json::to_string(&json!({
        "fingerprint": fp, "ts": ts, "data": data.clone()})).unwrap_or_default());
    json!({"cached": false, "since": ts, "fingerprint": fp, "data": data})
}

/// 把授权读到的内存条并进缓存，下次直接显示。
pub fn merge_sticks(sticks: Value) {
    if let Ok(txt) = std::fs::read_to_string(cache_path()) {
        if let Ok(mut v) = serde_json::from_str::<Value>(&txt) {
            v["data"]["ram"]["sticks"] = sticks;
            let _ = std::fs::write(cache_path(), serde_json::to_string(&v).unwrap_or_default());
        }
    }
}

pub fn report() -> Value {
    json!({"cpu": cpu_info(), "gpu": gpu_info(), "ram": ram_info(), "swap": swap_info(),
        "displays": displays(),
           "disk": disk_info(), "os": os_info(), "ts": crate::now()})
}


/// 第一张卡的显存（GB）
pub fn gpu_vram_gb() -> f64 {
    let smi = sh("nvidia-smi --query-gpu=memory.total --format=csv,noheader,nounits 2>/dev/null");
    smi.lines().next().and_then(|l| l.trim().parse::<f64>().ok()).map(|m| m / 1024.0).unwrap_or(0.0)
}

/// 第一张卡的剩余显存（GB）
pub fn free_vram_gb() -> f64 {
    let smi = sh("nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits 2>/dev/null");
    smi.lines().next().and_then(|l| l.trim().parse::<f64>().ok()).map(|m| m / 1024.0).unwrap_or(0.0)
}


/// 第一张卡名字
pub fn gpu_name() -> String {
    sh("nvidia-smi --query-gpu=name --format=csv,noheader 2>/dev/null").lines().next().unwrap_or("").trim().to_string()
}

/// 第一张卡的 CUDA compute capability（如 12.0 → 120）
pub fn cuda_cc() -> f64 {
    let v = sh("nvidia-smi --query-gpu=compute_cap --format=csv,noheader 2>/dev/null");
    v.lines().next().and_then(|l| l.trim().parse::<f64>().ok()).unwrap_or(0.0)
}


/// 轻量实时指标：GPU 利用/温度/显存、内存、swap、负载、模型盘剩余（不读 dmidecode/lsblk）
static CPU_PREV: std::sync::OnceLock<std::sync::Mutex<Option<(u64, u64, std::time::Instant)>>> = std::sync::OnceLock::new();

fn cpu_util() -> f64 {
    let txt = std::fs::read_to_string("/proc/stat").unwrap_or_default();
    let Some(line) = txt.lines().next() else { return 0.0 };
    let v: Vec<u64> = line.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 4 { return 0.0; }
    let idle = v[3] + v.get(4).copied().unwrap_or(0);
    let total: u64 = v.iter().sum();
    let m = CPU_PREV.get_or_init(|| std::sync::Mutex::new(None));
    let mut g = m.lock().unwrap();
    let util = if let Some((pt, pi, _)) = *g {
        let dt = total.saturating_sub(pt); let di = idle.saturating_sub(pi);
        if dt == 0 { 0.0 } else { (dt.saturating_sub(di)) as f64 * 100.0 / dt as f64 }
    } else { 0.0 };
    *g = Some((total, idle, std::time::Instant::now()));
    (util * 10.0).round() / 10.0
}

fn cpu_mhz() -> f64 {
    if let Ok(t) = std::fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq") {
        if let Ok(khz) = t.trim().parse::<f64>() { return khz / 1000.0; }
    }
    let t = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let mut sum = 0.0; let mut n = 0.0;
    for l in t.lines() {
        if let Some(v) = l.strip_prefix("cpu MHz") { if let Some(x) = v.split(':').nth(1).and_then(|x| x.trim().parse::<f64>().ok()) { sum += x; n += 1.0; } }
    }
    if n > 0.0 { sum / n } else { 0.0 }
}

pub fn live() -> Value {
    let mut gpus = vec![];
    let smi = sh("nvidia-smi --query-gpu=index,name,memory.total,memory.used,utilization.gpu,temperature.gpu,power.draw,clocks.sm,fan.speed --format=csv,noheader,nounits 2>/dev/null");
    for line in smi.lines() {
        let p: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
        if p.len() >= 6 {
            gpus.push(json!({
                "index": p[0].parse::<u64>().unwrap_or(0), "name": p[1],
                "vram_mib": p[2].parse::<f64>().unwrap_or(0.0), "used_mib": p[3].parse::<f64>().unwrap_or(0.0),
                "util_pct": p[4].parse::<f64>().unwrap_or(0.0), "temp_c": p[5].parse::<f64>().unwrap_or(0.0),
                "power_w": p.get(6).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0),
                "clock_mhz": p.get(7).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0),
                "fan_pct": p.get(8).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0),
            }));
        }
    }
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let kb = |k: &str| meminfo.lines().find(|l| l.starts_with(k))
        .and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) / 1048576.0;
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let loadv: Vec<f64> = load.split_whitespace().take(3).filter_map(|x| x.parse().ok()).collect();
    let dir = crate::storage::models_dir();
    let df = sh(&format!("df -B1 --output=used,avail '{}' | tail -1", dir.display()));
    let mut it = df.split_whitespace();
    let du: f64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0) / 1e9;
    let da: f64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0) / 1e9;
    let swap_total = kb("SwapTotal"); let swap_free = kb("SwapFree");
    json!({
        "ts": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        "gpu": gpus,
        "ram": {"total_gib": (kb("MemTotal")*10.0).round()/10.0, "avail_gib": (kb("MemAvailable")*10.0).round()/10.0, "cached_gib": (kb("Cached")*10.0).round()/10.0,
                 "used_gib": ((kb("MemTotal")-kb("MemAvailable"))*10.0).round()/10.0},
        "swap": {"total_gib": (swap_total*10.0).round()/10.0, "used_gib": ((swap_total-swap_free)*10.0).round()/10.0},
        "cpu": {"util": cpu_util(), "mhz": (cpu_mhz()*10.0).round()/10.0},
        "mem_detail": {"cached_gib": (kb("Cached")*10.0).round()/10.0, "buffers_gib": (kb("Buffers")*10.0).round()/10.0},
        "load": {"1m": loadv.first().copied().unwrap_or(0.0), "5m": loadv.get(1).copied().unwrap_or(0.0), "15m": loadv.get(2).copied().unwrap_or(0.0)},
        "models_disk": {"path": dir.display().to_string(), "used_gb": (du*10.0).round()/10.0, "avail_gb": (da*10.0).round()/10.0}
    })
}


/// 通过 Mutter DisplayConfig 读显示器：厂商 / 型号 / 当前分辨率 / 刷新率 / 尺寸
fn displays() -> Value {
    let out = sh("gdbus call --session --dest org.gnome.Mutter.DisplayConfig --object-path /org/gnome/Mutter/DisplayConfig --method org.gnome.Mutter.DisplayConfig.GetCurrentState 2>/dev/null");
    if out.trim().is_empty() { return json!([]); }
    let mut list = vec![];
    // 按 "('连接器', '厂商', '型号', '序列')" 分组
    let mut rest = out.as_str();
    while let Some(p) = rest.find("(('") {
        let seg = &rest[p..];
        let Some(endp) = seg.find(")],") else { break };
        let head = &seg[..endp.min(seg.len())];
        let toks: Vec<&str> = head.split('\'').filter(|x| !x.trim().is_empty() && !x.contains('(') && !x.contains(',')).collect();
        let conn = toks.first().map(|x| x.trim().to_string()).unwrap_or_default();
        let vendor = toks.get(1).map(|x| x.trim().to_string()).unwrap_or_default();
        let product = toks.get(2).map(|x| x.trim().to_string()).unwrap_or_default();
        // 当前模式：找 'is-current': <true> 前最近的一条
        let region = &seg[..endp.min(seg.len())];
        let mut res = String::new(); let mut hz = 0.0f64;
        if let Some(cur) = region.find("is-current") {
            let before = &region[..cur];
            if let Some(q) = before.rfind("@") {
                let tail_start = before[..q].rfind('\'').map(|x| x+1).unwrap_or(0);
                res = before[tail_start..q].to_string();
                let after = &before[q+1..];
                let num: String = after.chars().take_while(|c| c.is_ascii_digit() || *c=='.').collect();
                hz = num.parse().unwrap_or(0.0);
            }
        }
        if !conn.is_empty() {
            list.push(json!({"connector": conn, "vendor": vendor, "model": product,
                "resolution": res, "refresh_hz": (hz*10.0).round()/10.0}));
        }
        rest = &seg[endp..];
    }
    // 物理尺寸（英寸）来自 xrandr
    let xr = sh("DISPLAY=:0 xrandr --query 2>/dev/null");
    if let Some(line) = xr.lines().find(|l| l.contains(" connected") && l.contains("mm")) {
        let toks: Vec<&str> = line.split_whitespace().collect();
        let mut w = 0.0f64; let mut h = 0.0f64;
        for i in 0..toks.len() {
            if toks[i].ends_with("mm") && i + 2 < toks.len() && toks[i+1] == "x" {
                w = toks[i].trim_end_matches("mm").parse().unwrap_or(0.0);
                h = toks[i+2].trim_end_matches("mm").parse().unwrap_or(0.0);
                break;
            }
        }
        if w > 0.0 && h > 0.0 {
            let inch = ((w*w+h*h).sqrt()/25.4*10.0).round()/10.0;
            for d in list.iter_mut() { d["size_inch"] = json!(inch); }
        }
    }
    Value::Array(list)
}
