#!/usr/bin/env python3
"""格式转换工具的登记 / argv 构建 / 输出路径建议（原 backend/src/convert.rs 的 Python 版）。

Rust 端优先调用这里；脚本不可用时回退到内置 Rust 实现，保证兼容。
  convert_build.py --tools
  convert_build.py --build --tool basalt_nvfp4 --params '{"base":...,"checkpoint":...,"out_file":...}'
  convert_build.py --suggest --tool basalt_nvfp4 --params '{...}'
"""
import argparse, json, os, sys
from pathlib import Path

HF2GGUF = "/data/build/lcpp-new/llama.cpp-b13044/convert_hf_to_gguf.py"
PRISM_QUANT = "/data/opt/llama-prism/llama-quantize"
NEW_QUANT = "/data/build/lcpp-new/llama.cpp-b13044/build/bin/llama-quantize"
BASALT_CONV = "/data/apps/basalt/tools/convert/convert.py"
NINFER = "/data/build/ninfer-all/src/tools/convert/__main__.py"
LCPP = "/data/build/lcpp-new/llama.cpp-b13044"
PRISM = "/data/opt/llama-prism"
NINFER_CWD = "/data/build/ninfer-all/src"
BASALT_CWD = "/data/apps/basalt"


def exists(p):
    return Path(p).exists()


def tools():
    return {"ok": True, "tools": [
        {"id": "hf2gguf", "name": "HF 权重 → GGUF", "target": "gguf",
         "note": "llama.cpp 官方 convert_hf_to_gguf.py；支持 safetensors 目录，输出 bf16/f16/q8_0",
         "inputs": ["src_dir", "out_file", "outtype"],
         "available": exists(HF2GGUF), "missing": "" if exists(HF2GGUF) else HF2GGUF},
        {"id": "gguf_quant", "name": "GGUF 再量化", "target": "gguf",
         "note": "llama-quantize：把已转换的 GGUF 压到 Q4_K_M / Q5_K_M / Q8_0 等",
         "inputs": ["src_file", "out_file", "qtype"],
         "available": exists(PRISM_QUANT) or exists(NEW_QUANT),
         "missing": "" if (exists(PRISM_QUANT) or exists(NEW_QUANT)) else PRISM_QUANT},
        {"id": "basalt_pack", "name": "GGUF / HF → .basalt", "target": "basalt",
         "note": "basalt 官方 tools/convert/convert.py；支持 --checkpoint（Qwen3.5 系）或 --gguf + --mmproj",
         "inputs": ["src", "out_file", "mmproj"],
         "available": exists(BASALT_CONV), "missing": "" if exists(BASALT_CONV) else BASALT_CONV},
        {"id": "basalt_nvfp4", "name": "NVFP4 加速包（50 系）", "target": "basalt",
         "note": "从 NVIDIA ModelOpt 的 NVFP4 checkpoint 重建加速包：--sections-from 基础 .basalt + --checkpoint；dense 默认 Q6_K，--dense-q8-0 切 Q8_0。checkpoint 需 model-NNNNN-of-NNNNN 分片且张量为 weight/weight_scale/weight_scale_2（compressed-tensors 布局读不了）",
         "inputs": ["base", "checkpoint", "out_file"],
         "available": exists(BASALT_CONV), "missing": "" if exists(BASALT_CONV) else BASALT_CONV},
        {"id": "ninfer_pack", "name": "GGUF → .ninfer v3", "target": "ninfer",
         "note": "NInfer-all 的 tools.convert --recipe（如 bonsai2_27b_ternary）；需要其 Python 依赖",
         "inputs": ["src_file", "out_file", "recipe"],
         "available": exists(NINFER), "missing": "" if exists(NINFER) else NINFER},
    ]}


def _s(p, k):
    return (p.get(k) or "").strip() if isinstance(p.get(k), str) else (p.get(k) or "")


def build(tool, p):
    if tool == "hf2gguf":
        src, out = _s(p, "src_dir"), _s(p, "out_file")
        ty = _s(p, "outtype") or "bf16"
        if not src or not out:
            raise SystemExit("要填源目录和输出文件")
        return {"bin": "python3", "args": [HF2GGUF, src, "--outfile", out, "--outtype", ty], "cwd": LCPP}
    if tool == "gguf_quant":
        src, out = _s(p, "src_file"), _s(p, "out_file")
        ty = _s(p, "qtype") or "Q4_K_M"
        if not src or not out:
            raise SystemExit("要填源 GGUF 和输出文件")
        binp = PRISM_QUANT if exists(PRISM_QUANT) else NEW_QUANT
        return {"bin": binp, "args": [src, out, ty], "cwd": "/tmp"}
    if tool == "basalt_pack":
        src, out, mm = _s(p, "src"), _s(p, "out_file"), _s(p, "mmproj")
        if not src or not out:
            raise SystemExit("要填源（目录或 GGUF）和输出文件")
        a = ["tools/convert/convert.py"]
        if src.lower().endswith(".gguf"):
            a += ["--gguf", src]
            if mm:
                a += ["--mmproj", mm]
            else:
                a += ["--no-vision"]
        else:
            a += ["--checkpoint", src]
            if mm:
                a += ["--mmproj", mm]
        a += ["--out", out]
        return {"bin": "python3", "args": a, "cwd": BASALT_CWD}
    if tool == "basalt_nvfp4":
        base, ck, out = _s(p, "base"), _s(p, "checkpoint"), _s(p, "out_file")
        if not base or not ck or not out:
            raise SystemExit("要填基础 .basalt、NVFP4 checkpoint 目录和输出文件")
        a = ["tools/convert/convert.py", "--sections-from", base, "--checkpoint", ck]
        if p.get("dense_q8"):
            a += ["--dense-q8-0"]
        a += ["--out", out]
        return {"bin": "python3", "args": a, "cwd": BASALT_CWD}
    if tool == "ninfer_pack":
        src, out = _s(p, "src_file"), _s(p, "out_file")
        recipe = _s(p, "recipe") or "bonsai2_27b_ternary"
        if not src or not out:
            raise SystemExit("要填源文件和输出文件")
        return {"bin": "python3", "args": ["-m", "tools.convert", "--recipe", recipe,
                "--source", f"ternary={src}", "--components", "text,vision,mtp",
                "--proposal", "--name", "moestrata", "--out", out], "cwd": NINFER_CWD}
    raise SystemExit(f"没有这个工具：{tool}")


def _base_of(path):
    pp = Path(path)
    return pp.parent if pp.is_file() else pp


def _sanitize(n):
    return "".join(c if (c.isalnum() or c in "-_.") else "-" for c in n)


def _stem(path):
    return Path(path).stem or "model"


def suggest_out(tool, p):
    default_dir = Path("/data/models-moestrata/converted")
    if tool == "hf2gguf":
        src = _s(p, "src_dir")
        if not src:
            return None
        ty = _s(p, "outtype") or "bf16"
        d, name = _base_of(src), f"{_sanitize(_stem(src))}.{_sanitize(ty)}.gguf"
    elif tool == "gguf_quant":
        src = _s(p, "src_file")
        if not src:
            return None
        ty = _s(p, "qtype") or "Q4_K_M"
        d, name = _base_of(src), f"{_sanitize(_stem(src))}.{_sanitize(ty)}.gguf"
    elif tool == "basalt_pack":
        src = _s(p, "src")
        if not src:
            return None
        d, name = _base_of(src), f"{_sanitize(_stem(src))}.basalt"
    elif tool == "basalt_nvfp4":
        base = _s(p, "base")
        if not base:
            return None
        d, name = _base_of(base), f"{_sanitize(_stem(base))}-nvfp4.basalt"
    elif tool == "ninfer_pack":
        src = _s(p, "src_file")
        if not src:
            return None
        d, name = _base_of(src), f"{_sanitize(_stem(src))}.ninfer"
    else:
        return None
    d = default_dir if (str(d) == "" or not str(d).startswith("/data")) else d
    os.makedirs(d, exist_ok=True)
    return str(d / name)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tools", action="store_true")
    ap.add_argument("--build", action="store_true")
    ap.add_argument("--suggest", action="store_true")
    ap.add_argument("--tool", default="")
    ap.add_argument("--params", default="{}")
    a = ap.parse_args()
    p = json.loads(a.params or "{}")
    if a.tools:
        print(json.dumps(tools(), ensure_ascii=False))
    elif a.build:
        print(json.dumps(build(a.tool, p), ensure_ascii=False))
    elif a.suggest:
        r = suggest_out(a.tool, p)
        print(json.dumps({"ok": r is not None, "out_file": r}, ensure_ascii=False))
    else:
        ap.error("--tools / --build / --suggest 三选一")


if __name__ == "__main__":
    main()
