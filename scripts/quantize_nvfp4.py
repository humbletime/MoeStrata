#!/usr/bin/env python3
"""把 BF16/FP16 HF 模型量化为 NVFP4 checkpoint（llm-compressor）。

需要: pip install llmcompressor transformers accelerate
用法:
  python3 scripts/quantize_nvfp4.py --model Qwen/Qwen3.8-Flash-Next --out /data/models/checkpoints/Qwen3.8-NVFP4
"""
import argparse, os, sys

print("注意：llm-compressor/compressed-tensors 导出的是 weight_packed + weight_global_scale 布局，"
      "basalt 的 checkpoint reader 只吃 NVIDIA ModelOpt 布局（weight + weight_scale + weight_scale_2，"
      "分片名 model-NNNNN-of-NNNNN.safetensors）。自量化优先用 ModelOpt，或之后做命名/缩放适配。", flush=True)

ap = argparse.ArgumentParser()
ap.add_argument("--model", required=True)
ap.add_argument("--out", required=True)
ap.add_argument("--samples", type=int, default=20)
ap.add_argument("--seq-len", type=int, default=2048)
ap.add_argument("--dataset", default="perfectblend")
a = ap.parse_args()

try:
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer
    from llmcompressor import oneshot
    from llmcompressor.modifiers.quantization import QuantizationModifier
except Exception as e:
    sys.exit(f"缺少量化依赖: {e}\n先执行: pip install llmcompressor transformers accelerate")

print(f"[1/3] 加载 {a.model} ...", flush=True)
model = AutoModelForCausalLM.from_pretrained(a.model, torch_dtype=torch.bfloat16, trust_remote_code=True)
tok = AutoTokenizer.from_pretrained(a.model, trust_remote_code=True)

print("[2/3] NVFP4 量化（需要校准数据）...", flush=True)
recipe = QuantizationModifier(targets="Linear", scheme="NVFP4", ignore=["lm_head"])
oneshot(model=model, dataset=a.dataset, splits="train[:512]", recipe=recipe,
        max_seq_length=a.seq_len, num_calibration_samples=a.samples)

print("[3/3] 保存 checkpoint ...", flush=True)
os.makedirs(a.out, exist_ok=True)
model.save_pretrained(a.out, save_compressed=True)
tok.save_pretrained(a.out)
print("完成:", a.out)
