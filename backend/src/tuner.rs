//! 内置调优策略引擎（不依赖云端）：按模型结构 / 量化 / 硬件 / 引擎能力选方案。
use serde_json::{json, Value};

#[derive(Clone, Debug)]
pub struct ModelProfile {
    pub size_gb: f64,
    pub quant: String,
    pub moe: bool,
    pub active_b: Option<f64>,   // 形如 A4B/A3B
    pub has_mtp: bool,
    pub has_mmproj: bool,
    pub basalt: bool,
    pub ninfer: bool,
    pub is_hf: bool,   // HF 目录（safetensors）才能转 basalt
}

pub fn profile(path: &str) -> ModelProfile {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let size_gb = std::fs::metadata(path).map(|m| m.len() as f64 / 1e9).unwrap_or(0.0);
    let quants = ["iq1_s","iq1_m","iq2_xxs","iq2_xs","iq2_s","iq3_xxs","iq3_xs","iq3_s","iq4_xs","iq4_nl",
                  "q2_k","q3_k_s","q3_k_m","q3_k_l","q4_0","q4_1","q4_k_s","q4_k_m","q5_0","q5_k_s","q5_k_m",
                  "q6_k","q8_0","fp16","bf16","nvfp4","pq2","ptq1","mx8","dq6_k","dq8"];
    let quant = quants.iter().find(|q| name.contains(*q)).map(|s| s.to_string()).unwrap_or_default();
    let moe = name.contains("a4b") || name.contains("a3b") || name.contains("a95b") || name.contains("moe")
        || name.contains("-a2b") || name.contains("a1.5b");
    let active_b = name.split(|c: char| !(c.is_ascii_alphanumeric() || c=='.'))
        .find(|t| t.starts_with('a') && t.ends_with('b') && t.len() >= 3)
        .and_then(|t| t[1..t.len()-1].parse::<f64>().ok());
    ModelProfile {
        size_gb, quant, moe, active_b,
        has_mtp: name.contains("mtp") || name.contains("draft"),
        has_mmproj: name.contains("mmproj"),
        basalt: name.ends_with(".basalt"),
        ninfer: name.ends_with(".ninfer"),
        is_hf: std::path::Path::new(path).is_dir(),
    }
}

pub struct Hardware {
    pub vram_gb: f64, pub free_vram_gb: f64, pub ram_gb: f64, pub free_ram_gb: f64, pub cores: u64,
    pub gpu_name: String, pub cc: f64, pub vendored: String,
}

pub fn hardware() -> Hardware {
    let vram = crate::system::gpu_vram_gb();
    let free_vram = crate::system::free_vram_gb();
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let get = |k: &str| meminfo.lines().find(|l| l.starts_with(k))
        .and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) / 1048576.0;
    Hardware { vram_gb: vram, free_vram_gb: free_vram, ram_gb: get("MemTotal"), free_ram_gb: get("MemAvailable"),
        cores: std::thread::available_parallelism().map(|n| n.get() as u64).unwrap_or(8),
        gpu_name: crate::system::gpu_name(), cc: crate::system::cuda_cc(), vendored: "nvidia".into() }
}

/// 策略：返回（可实测的候选列表, 说明, 需要的能力）
fn resident_cap_gib(h: &Hardware) -> u64 {
    let cap = if cfg!(target_os = "windows") { h.ram_gb * 0.5 } else { h.ram_gb / 1.5 };
    cap.round().max(0.0) as u64
}

pub fn plan(p: &ModelProfile, h: &Hardware, engine: &str) -> Value {
    let fits = p.size_gb + 1.5 <= h.vram_gb;
    let partial = p.size_gb <= h.vram_gb * 1.25;

    let (strategy, why) = if p.basalt {
        ("basalt_native", "basalt 原生包：显存/内存分档由引擎自己调度，重点调 resident 与 kv")
    } else if p.ninfer {
        ("ninfer_pack", "NInfer 专用包：需配套 NInfer 运行时，参数空间受限")
    } else if fits && p.moe {
        ("moe_full_offload", "MoE 全量进显存：解码受带宽限制，优先 ubatch/草稿深度，不必 ncmoe")
    } else if fits {
        ("dense_full_offload", "稠密模型可整卡装下：解码≈显存带宽 / 每 token 读取量，调 ubatch/线程意义有限")
    } else if partial && p.moe {
        ("moe_partial", "MoE 略超显存：少量专家层留内存，ncmoe 微调 + KV 降精度")
    } else if p.moe {
        ("moe_offload", "MoE 远超显存：用 ncmoe 把专家层放内存，KV 必须 int8/q8_0")
    } else {
        ("dense_offload", "稠密模型放不下：ncmoe 分层 + 降 ctx，速度受 PCIe 限制")
    };

    let mut cands: Vec<Value> = vec![];
    let ub = if p.basalt { vec!["128","256"] }
        else if engine == "prism" || engine == "llamacpp" { vec!["256","512","1024"] }
        else { vec![] };
    for v in ub { cands.push(json!({"field":"ubatch","value":v,"why":"预填批大小，越大预填越快但吃显存"})); }
    if p.basalt {
        for v in ["512","1024"] { cands.push(json!({"field":"batch","value":v,"why":"逻辑批大小；过大在低显存上会增加峰值"})); }
        {
            let cap = resident_cap_gib(h);
            let vals: Vec<u64> = if p.size_gb > h.vram_gb * 1.35 {
                vec![0, cap / 2, cap]
            } else {
                vec![0, 4, 8]
            };
            for v in vals {
                let vs = v.to_string();
                if !cands.iter().any(|c| c["field"] == "resident" && c["value"] == vs) {
                    cands.push(json!({"field":"resident","value":vs,"why":"常驻专家显存/内存预算（GiB）；0 表示交给引擎自动"}));
                }
            }
        }
    }
    let threads = [8u64, 12, 16].iter().map(|v| v.to_string()).filter(|v| v.parse::<u64>().unwrap_or(0) <= h.cores).collect::<Vec<_>>();
    for v in threads { cands.push(json!({"field":"threads","value":v,"why":"CPU 线程；MoE 解码主要吃 GPU，线程过多反而抢占"})); }
    if !fits {
        for v in ["8","12","16","20"].iter() { cands.push(json!({"field":"ncmoe","value":v,"why":"专家层留内存的层数，换取显存余量"})); }
    } else if p.moe && p.basalt {
        for v in ["8","16"].iter() { cands.push(json!({"field":"ncmoe","value":v,"why":"MoE 专家层留内存，换取更多 KV/上下文显存"})); }
    }
    let kvs: Vec<&str> = if p.basalt { vec!["fp8","int8","k8v4"] } else { vec!["int8","q8_0"] };
    for v in kvs { cands.push(json!({"field":"kv","value":v,"why":"KV 精度；低精度省显存、长上下文更稳"})); }
    if p.has_mtp || engine == "prism" {
        for v in ["1","2","3","4"] { cands.push(json!({"field":"spec","value":v,"why":"MTP 草稿深度：2–3 通常最优，过深接受率下降"})); }
    }

    let deps_needed: Vec<Value> = if engine == "prism" {
        let ok = std::path::Path::new("/data/opt/llama-prism/llama-server").exists();
        if ok { vec![] } else { vec![json!({"name":"llama-prism 运行时","size_mb":180,"kind":"engine","note":"PrismML llama.cpp 分支，支持 MTP 草稿"})] }
    } else if engine == "basalt" {
        let ok = std::path::Path::new("/data/apps/basalt/bin/basalt").exists();
        if ok { vec![] } else { vec![json!({"name":"basalt 运行时","size_mb":120,"kind":"engine","note":"官方发布包"})] }
    } else if p.ninfer {
        vec![json!({"name":"NInfer runtime","size_mb":260,"kind":"engine","note":"iamwavecut/ninfer-all（当前编译失败，需 CUDA 13.5）"})]
    } else { vec![] };

    json!({
        "strategy": strategy, "why": why,
        "profile": {"size_gb": (p.size_gb*10.0).round()/10.0, "quant": p.quant, "moe": p.moe,
                    "active_b": p.active_b, "mtp": p.has_mtp, "mmproj": p.has_mmproj},
        "hardware": {"vram_gb": h.vram_gb, "free_vram_gb": h.free_vram_gb, "ram_gb": h.ram_gb, "free_ram_gb": h.free_ram_gb, "cores": h.cores},
        "fits": fits, "partial": partial,
        "candidates": cands, "deps": deps_needed,
        "note": "策略由内置规则生成；候选会逐个实测（重启→测速）后选最快。"
    })
}


pub fn recommend(p: &ModelProfile, h: &Hardware, engine_now: &str, prefs: &Value) -> Value {
    let ctx_pref = prefs["ctx"].as_u64().unwrap_or(32768);
    let need_vision = prefs["vision"].as_bool().unwrap_or(false);
    let allow_convert = prefs["allow_convert"].as_bool().unwrap_or(true);
    let speed_first = prefs["priority"].as_str().unwrap_or("speed") == "speed";

    let blackwell = h.cc >= 12.0;
    let ada = h.cc >= 8.9 && h.cc < 12.0;
    let basalt_ok = std::path::Path::new("/data/apps/basalt/bin/basalt").exists();
    let prism_ok = std::path::Path::new("/data/opt/llama-prism/llama-server").exists();
    let strata_ok = std::path::Path::new("/data/apps/strata/bin/strata").exists()
        || std::path::Path::new("/data/opt/strata/strata").exists();

    // 引擎优先级：硬件代际 × 格式 × 加速能力
    let (engine, why) = if p.basalt && basalt_ok {
        ("basalt", "已有 .basalt 包：Blackwell 上走 NVFP4 + 引擎内 MTP，速度上限最高")
    } else if p.has_mtp && prism_ok {
        ("prism", "GGUF 自带 MTP 头：用 llama-prism 开 --spec-type draft-mtp，单卡也能 +40% 解码")
    } else if blackwell && basalt_ok && allow_convert && p.is_hf {
        ("basalt", "50 系（sm_120）+ HF 权重：可转 .basalt，换 NVFP4 专家位 + MTP 草稿，通常比 gguf 快 30–80%")
    } else if blackwell && basalt_ok && allow_convert && p.quant == "gguf" {
        ("llamacpp", "GGUF 不能直接转 .basalt（需 HF 原始权重）；保持 llama.cpp 最稳，想要 NVFP4 需先换官方 HF 包")
    } else if p.has_mtp && prism_ok {
        ("prism", "GGUF 自带 MTP 头：用 llama-prism 开 --spec-type draft-mtp，单卡也能 +40% 解码")
    } else if ada && strata_ok && p.quant.starts_with("q") {
        ("strata", "40 系（Ada）：strata + DFlash 草稿在 Q4/Q5 上通常优于纯 llama.cpp")
    } else if ada {
        ("llamacpp", "40 系：llama.cpp 稳定；strata/DFlash 未安装时先保稳，装好后可再切")
    } else {
        ("llamacpp", "通用：按显存分层（ncmoe）+ KV 降精度，兼容性最好")
    };

    // 常驻专家：MoE 必开；装得下就放显存，装不下放内存
    let fits_all = p.size_gb + 1.5 <= h.vram_gb;
    let cap = resident_cap_gib(h);
    let resident_gib = if p.moe {
        if fits_all { 0 }
        else if p.size_gb <= h.vram_gb * 1.35 {
            ((4.0 + (p.size_gb - h.vram_gb).max(0.0).min(6.0) * 0.66).round() as u64).clamp(4, 8)
        } else {
            cap.min((p.size_gb - h.vram_gb).max(0.0) as u64)
        }
    } else { 0 };
    let resident_note = if !p.moe { "稠密模型没有专家缓存，常驻专家无效".to_string() }
        else if fits_all { "MoE 权重可整卡装下，专家常驻显存（resident=0 交给引擎自动）".to_string() }
        else if p.size_gb <= h.vram_gb * 1.35 { format!("权重与显存差距不大：常驻 {} GiB 专家在显存", resident_gib) }
        else { format!("权重远超显存：常驻专家上限 {} GiB（{}），避免反复读盘", resident_gib,
            if cfg!(target_os="windows") { "Windows = 总内存×50%" } else { "Linux = 总内存/1.5" }) };

    let kv = if ctx_pref >= 131072 || !fits_all { "int8" } else if speed_first { "q8_0" } else { "int8" };
    let ctx = if fits_all { ctx_pref } else { ctx_pref.min(32768) };

    // 格式转换建议
    let mut conversions = vec![];
    if p.has_mtp { conversions.push(json!({"to":"prism-mtp","tool":"llama-prism --spec-type draft-mtp","gain":"无需转换，直接启用 MTP 草稿","cost":"无"})); }
    if p.is_hf && basalt_ok {
        conversions.push(json!({"to":"basalt","tool":"basalt convert","gain":"NVFP4/MX8 + 引擎内 MTP，解码显著更快","cost":"需额外磁盘与 10–30 分钟转换"}));
    } else if p.quant == "gguf" {
        conversions.push(json!({"to":"hf-required","tool":"——","gain":"GGUF 无法直接转 .basalt；要 NVFP4 需下载官方 HF 原始权重再转","cost":"重新下载 100+ GB"}));
    }
    if p.basalt { conversions.push(json!({"to":"basalt-native","tool":"保持","gain":"已经是原生包","cost":"无"})); }

    let mut warnings = vec![];
    if need_vision && !p.has_mmproj && !p.basalt {
        warnings.push("当前模型没有视觉投影（mmproj），需要视觉请换 VL 模型或另配 mmproj");
    }
    if ctx_pref >= 262144 && h.vram_gb < 24.0 {
        warnings.push("262k 以上上下文在 16 GB 卡上会挤压专家缓存，实际可用窗口可能被 elastic KV 截断");
    }
    if !fits_all && p.size_gb > h.ram_gb as f64 * 0.8 {
        warnings.push("模型接近物理内存上限，长任务有 OOM 风险，建议降 ctx 或换更小量化");
    }

    json!({
        "engine": engine, "engine_now": engine_now, "why": why,
        "resident_gib": resident_gib, "resident_note": resident_note,
        "kv": kv, "ctx": ctx, "kv_reason": if !fits_all {"显存不够，KV 必须降精度"} else if ctx_pref>=131072 {"长上下文优先稳妥"} else {"速度快优先"},
        "conversions": conversions, "warnings": warnings,
        "gpu": {"name": h.gpu_name, "cc": h.cc, "vram_gb": h.vram_gb, "free_vram_gb": h.free_vram_gb,
                "class": if blackwell {"blackwell-50"} else if ada {"ada-40"} else {"legacy"}},
        "prefs": prefs,
    })
}


/// 递归找旁挂记忆表文件：Engram 文件名带 engram；Qwen 的 PLE 在 ple-table/ 下（文件名是 model-xxxxx.safetensors）
fn find_mem_sidecar(dir: &std::path::Path, depth: u8, under_ple: bool) -> (bool, bool, String) {
    let mut eng = false;
    let mut ple = false;
    let mut first = String::new();
    if depth == 0 { return (eng, ple, first); }
    let Ok(rd) = std::fs::read_dir(dir) else { return (eng, ple, first) };
    for e in rd.flatten() {
        let p = e.path();
        let n = e.file_name().to_string_lossy().to_lowercase();
        if p.is_dir() {
            let (a, b, c) = find_mem_sidecar(&p, depth - 1, under_ple || n.contains("ple"));
            if a && !eng { eng = true; if first.is_empty() { first = c.clone(); } }
            if b { ple = true; if first.is_empty() { first = c; } }
        } else {
            let is_eng = n.contains("engram");
            let is_ple = under_ple || n.contains("per_layer_token_embd") || n.contains("ple-table");
            if is_eng && !eng { eng = true; first = p.to_string_lossy().to_string(); }
            if is_ple { ple = true; if first.is_empty() { first = p.to_string_lossy().to_string(); } }
        }
        if eng && ple { break; }
    }
    (eng, ple, first)
}

/// 读 .basalt 的 header 段表 + meta JSON：记忆表真正的位置（PLE 在 gguf 张量里，Engram 是独立段）
fn read_basalt_meta(path: &str) -> Option<(Vec<(String, u64)>, Value)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let mut head = vec![0u8; 64 * 1024];
    let n = f.read(&mut head).ok()?;
    if n < 80 || &head[0..8] != b"BASALTMF" { return None; }
    let ns = u32::from_le_bytes(head[12..16].try_into().ok()?) as usize;
    if ns == 0 || ns > 500 { return None; }
    let mut sections = Vec::new();
    let mut meta_off = 0u64;
    let mut meta_size = 0u64;
    for i in 0..ns {
        let b = 64 + i * 128;
        if b + 128 > n { return None; }
        let name_bytes = &head[b..b + 64];
        let end = name_bytes.iter().position(|&x| x == 0).unwrap_or(64);
        let name = String::from_utf8_lossy(&name_bytes[..end]).to_string();
        let off = u64::from_le_bytes(head[b + 64..b + 72].try_into().ok()?);
        let size = u64::from_le_bytes(head[b + 72..b + 80].try_into().ok()?);
        if name == "meta" { meta_off = off; meta_size = size; }
        sections.push((name, size));
    }
    if meta_off == 0 || meta_size == 0 || meta_size > 32 * 1024 * 1024 { return None; }
    let mut buf = vec![0u8; meta_size as usize];
    f.seek(SeekFrom::Start(meta_off)).ok()?;
    f.read_exact(&mut buf).ok()?;
    let meta: Value = serde_json::from_slice(&buf).ok()?;
    Some((sections, meta))
}

/// Engram / PLE 记忆表：basalt 包内的一段条件记忆表——
/// DeepSeek-V4.1 / Hy4-flash 叫 engram，Qwen3.5 / Qwen3.8 叫 per_layer_token_embd（PLE）。
pub fn engram_info(model_file: &str, engine: &str) -> Value {
    let name = model_file.to_lowercase();
    let is_basalt = name.ends_with(".basalt");
    let is_qwen = name.contains("qwen3.8") || name.contains("qwen3.5") || name.contains("qwen35");
    // 支持记忆表的架构：DeepSeek-V4.1 / Hy4-flash（Engram），Qwen3.5 / Qwen3.8（PLE）
    let family_known = is_qwen
        || name.contains("deepseek41") || name.contains("deepseek-v4.1") || name.contains("v4.1-flash")
        || name.contains("hy4") || name.contains("hy4flash");
    let mut has_engram = false;
    let mut has_ple = false;
    let mut section_bytes: u64 = 0;
    let mut ple_rows: u64 = 0;
    let mut ple_row_bytes: u64 = 0;
    let mut table_dir = String::new();
    if is_basalt {
        if let Some((sections, meta)) = read_basalt_meta(model_file) {
            // Engram：独立段或 meta 里的 engram 对象
            if let Some((_, size)) = sections.iter().find(|(n, sz)| n == "engram" && *sz > 0) {
                has_engram = true;
                section_bytes = *size;
            }
            if has_engram || meta.get("engram").map(|e| e.is_object()).unwrap_or(false) {
                has_engram = true;
                if section_bytes == 0 {
                    section_bytes = meta["engram"]["bytes"].as_u64().unwrap_or(0);
                }
            }
            // PLE：meta.tensors 里的 per_layer_token_embd.weight（Q8_0/Q5_0/…）
            if let Some(t) = meta.get("tensors").and_then(|x| x.get("per_layer_token_embd.weight")) {
                let bytes = t["bytes"].as_u64().unwrap_or(0);
                if bytes > 0 {
                    has_ple = true;
                    section_bytes = section_bytes.max(bytes);
                    ple_rows = t["shape"].as_array().and_then(|a| a.get(1))
                        .and_then(|x| x.as_u64()).unwrap_or(0);
                    if ple_rows > 0 { ple_row_bytes = bytes / ple_rows; }
                }
            }
        }
    }
    // 同目录（含 engram-dl/、ple-table/ 之类子目录）是否有独立记忆表文件
    let (mut side_eng, mut side_ple, mut sidecar) = (false, false, String::new());
    if let Some(dir) = std::path::Path::new(model_file).parent() {
        let (a, b, c) = find_mem_sidecar(dir, 3, false);
        side_eng = a; side_ple = b; sidecar = c;
    }
    let has_engram = has_engram || side_eng;
    let has_ple = has_ple || side_ple;
    if let Some(dir) = std::path::Path::new(model_file).parent() {
        let dl = dir.join("engram-dl");
        if let Ok(rd) = std::fs::read_dir(&dl) {
            for e in rd.flatten() {
                let p = e.path();
                if p.join("ple-table").is_dir() || p.join("engram").is_dir() {
                    table_dir = p.to_string_lossy().to_string();
                    break;
                }
            }
        }
    }
    let present = has_engram || has_ple;
    let kind = match (has_engram, has_ple) {
        (true, true) => "engram+ple",
        (true, false) => "engram",
        (false, true) => "ple",
        _ => if is_qwen { "ple" } else { "engram" },
    };
    let supported = is_basalt && engine == "basalt" && (family_known || present);
    let reason = if engine != "basalt" {
        "当前引擎不支持 Engram/PLE（只有 basalt 引擎实现）".to_string()
    } else if !is_basalt {
        "不是 .basalt 包，记忆表无法挂载".to_string()
    } else if !family_known && !present {
        "该模型架构没有 Engram/PLE（仅 DeepSeek-V4.1-Flash / Hy4-flash 的 Engram，与 Qwen3.5/3.8 的 PLE）".to_string()
    } else if !present {
        "包内没有记忆表段".to_string()
    } else { String::new() };
    json!({
        "supported": supported, "present": present, "family_known": family_known,
        "kind": kind, "expect": if is_qwen { "ple" } else { "engram" },
        "has_engram": has_engram, "has_ple": has_ple,
        "bytes": section_bytes, "sidecar": sidecar, "reason": reason, "table_dir": table_dir,
        "rows": ple_rows, "row_bytes": ple_row_bytes,
        "note": "记忆表是包内的一段条件记忆表（Engram 或 PLE），按需从磁盘读，不常驻显存；Engram 或 PLE 有其一即可"
    })
}
/// 这个 .basalt 是否已经是 NVFP4 加速格式（文件名或 meta 里的量化标记）
pub fn is_nvfp4(model_file: &str) -> bool {
    let n = model_file.to_lowercase();
    if n.contains("nvfp4") { return true; }
    if n.ends_with(".basalt") {
        if let Some((_, meta)) = read_basalt_meta(model_file) {
            if meta.get("quant").and_then(|x| x.as_str()).map(|x| x.eq_ignore_ascii_case("nvfp4")).unwrap_or(false) {
                return true;
            }
            if meta.to_string().to_uppercase().contains("\"NVFP4\"") { return true; }
        }
    }
    false
}
