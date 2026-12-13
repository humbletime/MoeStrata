//! 模型格式转换：把开源社区的转换器登记成可执行工具，统一跑后台任务并留日志。
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;

#[derive(Clone, Serialize)]
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub target: &'static str,
    pub note: &'static str,
    pub inputs: &'static [&'static str],
    pub available: bool,
    pub missing: String,
}

fn exists(p: &str) -> bool { Path::new(p).exists() }

pub fn tools() -> Value {
    let hf2gguf = "/data/build/lcpp-new/llama.cpp-b13044/convert_hf_to_gguf.py";
    let prism = "/data/opt/llama-prism";
    let quant_prism = format!("{prism}/llama-quantize");
    let quant_prism = format!("{prism}/llama-quantize"); let quant_prism = quant_prism.as_str(); let quant_new = "/data/build/lcpp-new/llama.cpp-b13044/build/bin/llama-quantize";
    let basalt_conv = "/data/apps/basalt/tools/convert/convert.py";
    let ninfer = "/data/build/ninfer-all/src/tools/convert/__main__.py";
    let list = vec![
        Tool { id: "hf2gguf", name: "HF 权重 → GGUF", target: "gguf",
            note: "llama.cpp 官方 convert_hf_to_gguf.py；支持 safetensors 目录，输出 bf16/f16/q8_0",
            inputs: &["src_dir", "out_file", "outtype"],
            available: exists(hf2gguf), missing: if exists(hf2gguf) { "".into() } else { hf2gguf.into() } },
        Tool { id: "gguf_quant", name: "GGUF 再量化", target: "gguf",
            note: "llama-quantize：把已转换的 GGUF 压到 Q4_K_M / Q5_K_M / Q8_0 等",
            inputs: &["src_file", "out_file", "qtype"],
            available: exists(quant_prism) || exists(quant_new), missing: if exists(quant_prism) || exists(quant_new) { "".into() } else { quant_prism.into() } },
        Tool { id: "basalt_pack", name: "GGUF / HF → .basalt", target: "basalt",
            note: "basalt 官方 tools/convert/convert.py；支持 --checkpoint（Qwen3.5 系）或 --gguf + --mmproj",
            inputs: &["src", "out_file", "mmproj"],
            available: exists(basalt_conv), missing: if exists(basalt_conv) { "".into() } else { basalt_conv.into() } },
        Tool { id: "basalt_nvfp4", name: "NVFP4 加速包（50 系）", target: "basalt",
            note: "从 NVIDIA ModelOpt 的 NVFP4 checkpoint 重建加速包：--sections-from 基础 .basalt + --checkpoint；dense 默认 Q6_K，--dense-q8-0 切 Q8_0。checkpoint 需 model-NNNNN-of-NNNNN 分片且张量为 weight/weight_scale/weight_scale_2（compressed-tensors 布局读不了）",
            inputs: &["base", "checkpoint", "out_file"],
            available: exists(basalt_conv), missing: if exists(basalt_conv) { "".into() } else { basalt_conv.into() } },
        Tool { id: "ninfer_pack", name: "GGUF → .ninfer v3", target: "ninfer",
            note: "NInfer-all 的 tools.convert --recipe（如 bonsai2_27b_ternary）；需要其 Python 依赖",
            inputs: &["src_file", "out_file", "recipe"],
            available: exists(ninfer), missing: if exists(ninfer) { "".into() } else { ninfer.into() } },
    ];
    json!({"ok": true, "tools": list})
}

pub fn build(tool: &str, p: &Value) -> Result<(String, Vec<String>, String), String> {
    let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
    match tool {
        "hf2gguf" => {
            let src = s("src_dir"); let out = s("out_file"); let ty = if s("outtype").is_empty() { "bf16".into() } else { s("outtype") };
            if src.is_empty() || out.is_empty() { return Err("要填源目录和输出文件".into()); }
            Ok(("python3".into(), vec![
                "/data/build/lcpp-new/llama.cpp-b13044/convert_hf_to_gguf.py".into(), src,
                "--outfile".into(), out, "--outtype".into(), ty], "/data/build/lcpp-new/llama.cpp-b13044".into()))
        }
        "gguf_quant" => {
            let src = s("src_file"); let out = s("out_file"); let ty = if s("qtype").is_empty() { "Q4_K_M".into() } else { s("qtype") };
            if src.is_empty() || out.is_empty() { return Err("要填源 GGUF 和输出文件".into()); }
            let bin = if exists("/data/opt/llama-prism/llama-quantize") { "/data/opt/llama-prism/llama-quantize" }
                      else { "/data/build/lcpp-new/llama.cpp-b13044/build/bin/llama-quantize" };
            Ok((bin.into(), vec![src, out, ty], "/tmp".into()))
        }
        "basalt_pack" => {
            let src = s("src"); let out = s("out_file"); let mmproj = s("mmproj");
            if src.is_empty() || out.is_empty() { return Err("要填源（目录或 GGUF）和输出文件".into()); }
            let mut a = vec!["tools/convert/convert.py".into()];
            if src.to_lowercase().ends_with(".gguf") {
                a.push("--gguf".into()); a.push(src);
                if mmproj.is_empty() { a.push("--no-vision".into()); } else { a.push("--mmproj".into()); a.push(mmproj); }
            } else {
                a.push("--checkpoint".into()); a.push(src);
                if !mmproj.is_empty() { a.push("--mmproj".into()); a.push(mmproj); }
            }
            a.push("--out".into()); a.push(out);
            Ok(("python3".into(), a, "/data/apps/basalt".into()))
        }
        "basalt_nvfp4" => {
            let base = s("base"); let ck = s("checkpoint"); let out = s("out_file");
            if base.is_empty() || ck.is_empty() || out.is_empty() {
                return Err("要填基础 .basalt、NVFP4 checkpoint 目录和输出文件".into());
            }
            // --sections-from + --checkpoint 路径：dense 默认 Q6_K，--dense-q8-0 切 Q8_0；
            // --nvfp4/--dense-q6k 属于 hy4flash 路径，这里是 no-op，不要带。
            let mut a = vec!["tools/convert/convert.py".to_string(),
                "--sections-from".into(), base, "--checkpoint".into(), ck,
                "--out".into(), out];
            if p["dense_q8"].as_bool().unwrap_or(false) { a.push("--dense-q8-0".into()); }
            Ok(("python3".into(), a, "/data/apps/basalt".into()))
        }
        "ninfer_pack" => {
            let src = s("src_file"); let out = s("out_file"); let recipe = if s("recipe").is_empty() { "bonsai2_27b_ternary".into() } else { s("recipe") };
            if src.is_empty() || out.is_empty() { return Err("要填源文件和输出文件".into()); }
            Ok(("python3".into(), vec!["-m".into(), "tools.convert".into(),
                "--recipe".into(), recipe, "--source".into(), format!("ternary={src}"),
                "--components".into(), "text,vision,mtp".into(), "--proposal".into(),
                "--name".into(), "moestrata".into(), "--out".into(), out], "/data/build/ninfer-all/src".into()))
        }
        other => Err(format!("没有这个工具：{other}")),
    }
}

/// 输出文件留空时，按源/基础包自动生成最终文件名和目录。
pub fn suggest_out(tool: &str, p: &Value) -> Option<String> {
    let s = |k: &str| p[k].as_str().unwrap_or("").trim().to_string();
    let base_of = |path: &str| -> std::path::PathBuf {
        let pp = std::path::Path::new(path);
        if pp.is_file() { pp.parent().map(|x| x.to_path_buf()).unwrap_or_default() }
        else { pp.to_path_buf() }
    };
    let sanitize = |n: &str| n.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect::<String>();
    let stem_of = |path: &str| std::path::Path::new(path).file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "model".into());
    let default_dir = std::path::PathBuf::from("/data/models-moestrata/converted");
    let (dir, name) = match tool {
        "hf2gguf" => {
            let src = s("src_dir"); if src.is_empty() { return None; }
            let ty = if s("outtype").is_empty() { "bf16".into() } else { s("outtype") };
            let d = base_of(&src);
            (d, format!("{}.{}.gguf", sanitize(&stem_of(&src)), sanitize(&ty)))
        }
        "gguf_quant" => {
            let src = s("src_file"); if src.is_empty() { return None; }
            let ty = if s("qtype").is_empty() { "Q4_K_M".into() } else { s("qtype") };
            (base_of(&src), format!("{}.{}.gguf", sanitize(&stem_of(&src)), sanitize(&ty)))
        }
        "basalt_pack" => {
            let src = s("src"); if src.is_empty() { return None; }
            (base_of(&src), format!("{}.basalt", sanitize(&stem_of(&src))))
        }
        "basalt_nvfp4" => {
            let base = s("base"); if base.is_empty() { return None; }
            (base_of(&base), format!("{}-nvfp4.basalt", sanitize(&stem_of(&base))))
        }
        "ninfer_pack" => {
            let src = s("src_file"); if src.is_empty() { return None; }
            (base_of(&src), format!("{}.ninfer", sanitize(&stem_of(&src))))
        }
        _ => return None,
    };
    let dir = if dir.as_os_str().is_empty() || !dir.starts_with("/data") { default_dir } else { dir };
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(name).to_string_lossy().to_string())
}
