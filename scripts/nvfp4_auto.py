#!/usr/bin/env python3
"""从现有 .basalt 模型自动制作 NVFP4 加速包。

流程：识别模型名 -> 在 HF 找匹配的 NVFP4 checkpoint -> hf download -> basalt convert.py。
可重复运行：checkpoint 已下载、输出已存在时会跳过对应步骤。

用法:
  python3 scripts/nvfp4_auto.py --base /data/models-moestrata/downloads/models/Qwen3.8-FN-UD-Q4_K_XL.basalt --dry-run
  python3 scripts/nvfp4_auto.py --base ... --yes
"""
import argparse, json, os, re, subprocess, sys, time, urllib.parse, urllib.request

HF = os.path.expanduser("~/.local/bin/hf")
CONVERT = "/data/apps/basalt/tools/convert/convert.py"
CKPT_ROOT = "/data/models/checkpoints"
OUT_ROOT = "/data/models-moestrata/downloads/models"

def stage(msg):
    print(f"[stage] {msg}", flush=True)


def model_name(base: str) -> str:
    stem = os.path.splitext(os.path.basename(base))[0]
    n = re.sub(r"-(UD|Q\d).*$", "", stem, flags=re.I)
    n = re.sub(r"-(NVFP4|DQ\d+|FP8|BF16).*$", "", n, flags=re.I)
    n = n.replace("Qwen3.8-FN", "Qwen3.8-Flash-Next").replace("Qwen4-", "Qwen4-")
    return n


def hf_search(q: str):
    url = "https://huggingface.co/api/models?" + urllib.parse.urlencode(
        {"search": q, "limit": 30, "sort": "downloads", "direction": -1})
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "MoeStrata"}), timeout=20) as r:
            return json.load(r)
    except Exception:
        return []


def score(repo: str) -> int:
    low = repo.lower()
    if "basalt" in low or "gguf" in low:
        return -1
    if not ("nvfp4" in low or "modelopt" in low):
        return -1
    s = 0
    if low.startswith("nvidia/"): s += 60
    if low.startswith("radixark/"): s += 50
    if "kenwaylabs/" in low: s += 30
    if low.endswith("nvfp4"): s += 10
    return s


def find_checkpoint(name: str):
    seen = {}
    for q in (f"{name} nvfp4", f"{name} modelopt", name):
        for m in hf_search(q):
            rid = m.get("id", "")
            sc = score(rid)
            if sc >= 0 and rid not in seen:
                seen[rid] = {"id": rid, "score": sc, "downloads": m.get("downloads", 0)}
        if len(seen) >= 3: break
    items = sorted(seen.values(), key=lambda x: (-x["score"], -x["downloads"]))
    return items[:5]


def find_bf16(name):
    seen = {}
    for q in (name, name + " BF16"):
        for m in hf_search(q):
            rid = m.get("id", "")
            low = rid.lower()
            if not rid or any(x in low for x in ("gguf", "nvfp4", "awq", "gptq", "int4", "q4_", "q8_", "basalt")):
                continue
            sc = 0
            if low.startswith("qwen/"): sc += 20
            if low.startswith("nvidia/"): sc += 15
            if m.get("downloads", 0) > 1000: sc += 10
            seen[rid] = {"id": rid, "score": sc, "downloads": m.get("downloads", 0)}
    return sorted(seen.values(), key=lambda x: (-x["score"], -x["downloads"]))[:5]


def quantize(bf16, out):
    dep = subprocess.run([sys.executable, "-c", "import llmcompressor"], capture_output=True)
    if dep.returncode != 0:
        print("缺少 llmcompressor；请先: pip install llmcompressor transformers accelerate", file=sys.stderr)
        return 1
    return run([sys.executable, os.path.join(os.path.dirname(__file__), "quantize_nvfp4.py"),
                "--model", bf16, "--out", out],
               log=f"/data/apps/moestrata/convert/quant-{os.path.basename(out)}.log")


def run(cmd, log=None):
    print("+", " ".join(cmd), flush=True)
    if log:
        with open(log, "a") as f:
            f.write("\n+ " + " ".join(cmd) + "\n")
            p = subprocess.Popen(cmd, stdout=f, stderr=subprocess.STDOUT)
            return p.wait()
    return subprocess.call(cmd)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", required=True)
    ap.add_argument("--repo", default="")
    ap.add_argument("--out", default="")
    ap.add_argument("--yes", action="store_true")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--dense-q8", action="store_true")
    a = ap.parse_args()
    if not os.path.isfile(a.base):
        sys.exit(f"基础包不存在: {a.base}")
    name = model_name(a.base)
    stage("查找匹配的 NVFP4 checkpoint")
    print(f"模型名: {name}", flush=True)
    repo = a.repo
    if not repo:
        items = find_checkpoint(name)
        if not items:
            stage("没有 NVFP4 checkpoint，回退 BF16 量化")
            print("没有现成 NVFP4 checkpoint，回退到 BF16 原模型量化。", flush=True)
            bf = find_bf16(name)
            if not bf:
                sys.exit("既没有 NVFP4 checkpoint，也没有找到 BF16 原模型。")
            print("BF16 候选:")
            for it in bf: print(f"  {it['id']}  downloads={it['downloads']}")
            bf_repo = bf[0]["id"]
            bf_dir = os.path.join(CKPT_ROOT, "bf16_" + bf_repo.replace("/", "_"))
            qdir = os.path.join(CKPT_ROOT, "quantized_" + name.replace(" ", "_"))
            print(f"BF16: {bf_repo}\n  目录: {bf_dir}\n量化输出: {qdir}")
            if a.dry_run:
                return
            os.makedirs(CKPT_ROOT, exist_ok=True)
            if not os.path.isdir(bf_dir):
                stage("下载 BF16 原模型")
                rc = run([HF, "download", bf_repo, "--local-dir", bf_dir])
                if rc != 0: sys.exit("BF16 下载失败")
            if not os.path.exists(os.path.join(qdir, "config.json")):
                stage("NVFP4 量化 BF16 → checkpoint")
                rc = quantize(bf_dir, qdir)
                if rc != 0: sys.exit("NVFP4 量化失败")
            repo = "local/" + name
            ckpt = qdir
        repo = items[0]["id"]
        print("候选 checkpoint:", flush=True)
        for it in items:
            print(f"  {it['id']}  score={it['score']} downloads={it['downloads']}")
        if not a.yes and not a.dry_run:
            repo = input(f"使用 {repo}? [y/N] ").strip().lower()
            if repo not in ("y", "yes"):
                sys.exit("已取消")
            repo = items[0]["id"]
    if not locals().get("ckpt"):
        ckpt = os.path.join(CKPT_ROOT, repo.replace("/", "_"))
    out = a.out or os.path.join(OUT_ROOT, re.sub(r"\.basalt$", "", os.path.basename(a.base), flags=re.I) + "-nvfp4.basalt")
    print(f"checkpoint: {repo}\n  目录: {ckpt}\n输出: {out}")
    if a.dry_run:
        return
    os.makedirs(CKPT_ROOT, exist_ok=True)
    if not os.path.isdir(ckpt) or not os.path.exists(os.path.join(ckpt, "config.json")):
        stage("下载 NVFP4 checkpoint")
        t0 = time.time()
        rc = run([HF, "download", repo, "--local-dir", ckpt], log=f"/data/apps/moestrata/convert/ckpt-{repo.replace('/','_')}.log")
        print(f"下载耗时 {time.time()-t0:.0f}s rc={rc}")
        if rc != 0:
            sys.exit("checkpoint 下载失败")
    if os.path.exists(out):
        print(f"输出已存在，跳过转换: {out}")
        return
    cmd = ["python3", CONVERT, "--sections-from", a.base, "--checkpoint", ckpt, "--nvfp4"]
    if a.dense_q8: cmd.append("--dense-q8-0")
    else: cmd.append("--dense-q6k")
    cmd += ["--out", out, "--name", name + " NVFP4"]
    if not a.yes:
        input("按 Enter 开始转换…")
    stage("打包 .basalt（NVFP4）")
    t0 = time.time()
    rc = run(cmd, log=f"/data/apps/moestrata/convert/nvfp4-{int(time.time())}.log")
    print(f"转换耗时 {time.time()-t0:.0f}s rc={rc}", flush=True)
    if rc == 0:
        print(f"[done] out={out}", flush=True)
    else:
        print("[failed] 转换失败，查看日志", flush=True)


if __name__ == "__main__":
    main()
