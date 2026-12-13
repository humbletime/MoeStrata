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


def score(repo: str, tags=None) -> int:
    low = repo.lower()
    tset = {str(t).lower() for t in (tags or [])}
    if "basalt" in low or "gguf" in low:
        return -1
    if not ("nvfp4" in low or "modelopt" in low or "fp4" in tset):
        return -1
    s = 0
    # basalt 的 checkpoint reader 只吃 NVIDIA ModelOpt 布局；compressed-tensors 命名对不上
    if tset & {"modelopt", "model optimizer", "fp4", "nvfp4"}:
        s += 25
    if tset & {"compressed-tensors", "llm-compressor"}:
        s -= 45
    if low.startswith("nvidia/"): s += 60
    if low.startswith("radixark/"): s += 50
    if "kenwaylabs/" in low: s += 30
    if low.endswith("nvfp4"): s += 10
    return s


_TREE = {}

def repo_shard_style(repo: str) -> str:
    """下载前先看仓库文件树：basalt 要 model-NNNNN-of-NNNNN.safetensors。"""
    if repo in _TREE:
        return _TREE[repo]
    style = "unknown"
    for _ in range(2):
        try:
            url = f"https://huggingface.co/api/models/{urllib.parse.quote(repo, safe='/')}?files=true"
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "MoeStrata"}), timeout=15) as r:
                d = json.load(r)
            names = [f.get("rfilename", "") for f in d.get("siblings", [])]
            if any(re.search(r"^model-\d+-of-\d+\.safetensors$", n) for n in names):
                style = "model-of"
            elif any(re.search(r"^tensors/model-\d+-of-\d+\.safetensors$", n) for n in names):
                style = "fp4-local"
            elif any(re.search(r"^layer-\d+-experts-.*\.safetensors$", n) for n in names):
                style = "layer-experts"
            break
        except Exception:
            continue
    _TREE[repo] = style
    return style


def find_checkpoint(name: str):
    seen = {}
    for q in (f"{name} nvfp4", f"{name} modelopt", name):
        for m in hf_search(q):
            rid = m.get("id", "")
            sc = score(rid, m.get("tags"))
            if sc >= 0 and rid not in seen:
                seen[rid] = {"id": rid, "score": sc, "downloads": m.get("downloads", 0)}
        if len(seen) >= 8: break
    items = sorted(seen.values(), key=lambda x: (-x["score"], -x["downloads"]))[:8]
    for it in items:
        st = repo_shard_style(it["id"])
        it["shard_style"] = st
        if st == "model-of": it["score"] += 25
        elif st == "layer-experts": it["score"] -= 40
        elif st == "fp4-local": it["score"] += 10
    items.sort(key=lambda x: (-x["score"], -x["downloads"]))
    return items[:5]


def st_header(path: str):
    """safetensors 头部：前 8 字节小端 u64 是 JSON 长度。"""
    import struct
    try:
        with open(path, "rb") as f:
            n = f.read(8)
            if len(n) < 8:
                return None
            hlen = struct.unpack("<Q", n)[0]
            if hlen <= 0 or hlen > 64 * 1024 * 1024:
                return None
            return json.loads(f.read(hlen))
    except Exception:
        return None


def inspect_ckpt(d: str) -> dict:
    """判断 checkpoint 布局：ModelOpt（basalt 能读）还是 compressed-tensors（读不了）。"""
    info = {"dir": d, "shards": 0, "layout": "unknown"}
    if not os.path.isdir(d):
        info["layout"] = "missing"
        return info
    pat = re.compile(r"model-\d+-of-\d+\.safetensors$")
    shards = sorted(x for x in os.listdir(d) if pat.search(x))
    sub = os.path.join(d, "tensors")
    if not shards and os.path.isdir(sub):
        shards = sorted(x for x in os.listdir(sub) if pat.search(x))
        info["fp4_local"] = True
        info["shard_style"] = "fp4-local"
    elif shards:
        info["shard_style"] = "model-of"
    else:
        layerish = [x for x in os.listdir(d) if re.search(r"layer-\d+-experts-.*\.safetensors$", x)]
        info["shard_style"] = "layer-experts" if layerish else "none"
        info["shards"] = len(layerish)
    if info.get("shard_style") in ("model-of", "fp4-local"):
        info["shards"] = len(shards)
    if shards:
        p = os.path.join(d, shards[0]) if not info.get("fp4_local") else os.path.join(sub, shards[0])
        h = st_header(p)
        if h:
            names = [k for k in h.keys() if k != "__metadata__"]
            info["tensor_sample"] = [k for k in names if "experts.0." in k][:4] or names[:4]
            scale2 = any(k.endswith("weight_scale_2") for k in names)
            packed = any(k.endswith("weight_packed") for k in names)
            gscale = any(k.endswith("weight_global_scale") for k in names)
            if packed and gscale and not scale2:
                info["layout"] = "compressed-tensors"
            elif scale2:
                info["layout"] = "modelopt"
    info["basalt_ok"] = info.get("layout") == "modelopt" and info.get("shard_style") in ("model-of", "fp4-local")
    cfg = os.path.join(d, "config.json")
    if os.path.isfile(cfg):
        try:
            c = json.load(open(cfg, encoding="utf-8"))
            tc = c.get("text_config", c)
            info["model_type"] = c.get("model_type")
            info["layers"] = tc.get("num_hidden_layers")
            info["experts"] = tc.get("num_experts")
        except Exception:
            pass
    return info


def repo_safetensors(repo: str):
    """仓库里的 .safetensors 文件名（用于下载完整性检查）。"""
    try:
        url = f"https://huggingface.co/api/models/{urllib.parse.quote(repo, safe='/')}?files=true"
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "MoeStrata"}), timeout=15) as r:
            d = json.load(r)
        return [f.get("rfilename", "") for f in d.get("siblings", []) if f.get("rfilename", "").endswith(".safetensors")]
    except Exception:
        return []


def missing_local(repo: str, d: str):
    if not os.path.isdir(d):
        return repo_safetensors(repo)
    have = set(os.listdir(d))
    return [n for n in repo_safetensors(repo) if os.path.basename(n) not in have]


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
    ap.add_argument("--check", action="store_true", help="只检查 checkpoint 布局，不下载不转换")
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
            print(f"  {it['id']}  score={it['score']} downloads={it['downloads']} 分片={it.get('shard_style','?')}")
        if not a.yes and not a.dry_run:
            repo = input(f"使用 {repo}? [y/N] ").strip().lower()
            if repo not in ("y", "yes"):
                sys.exit("已取消")
            repo = items[0]["id"]
    if not locals().get("ckpt"):
        ckpt = os.path.join(CKPT_ROOT, repo.replace("/", "_"))
    out = a.out or os.path.join(OUT_ROOT, re.sub(r"\.basalt$", "", os.path.basename(a.base), flags=re.I) + "-nvfp4.basalt")
    print(f"checkpoint: {repo}\n  目录: {ckpt}\n输出: {out}")
    if a.check:
        print(json.dumps(inspect_ckpt(ckpt), ensure_ascii=False, indent=1))
        return
    if a.dry_run:
        return
    os.makedirs(CKPT_ROOT, exist_ok=True)
    clog = f"/data/apps/moestrata/convert/ckpt-{repo.replace('/','_')}.log"
    t0 = time.time()
    if not os.path.isdir(ckpt) or not os.path.exists(os.path.join(ckpt, "config.json")):
        stage("下载 NVFP4 checkpoint")
        rc = run([HF, "download", repo, "--local-dir", ckpt], log=clog)
        print(f"下载耗时 {time.time()-t0:.0f}s rc={rc}")
        if rc != 0:
            sys.exit("checkpoint 下载失败")
    # 下载可能中断漏掉个别分片（例如 PLE/n-gram 表）；补齐后再转换，避免 basalt 报 no ngram_embedding
    for _ in range(3):
        miss = missing_local(repo, ckpt)
        if not miss:
            break
        stage(f"补齐缺失分片: {', '.join(miss[:6])}")
        rc = run([HF, "download", repo, "--local-dir", ckpt], log=clog)
        if rc != 0:
            break
    miss = missing_local(repo, ckpt)
    if miss:
        sys.exit(f"checkpoint 仍缺文件: {', '.join(miss[:8])}；重跑 hf download 或换仓库")
    info = inspect_ckpt(ckpt)
    print(f"checkpoint 布局: {info.get('layout')} · 分片 {info.get('shards', 0)}（{info.get('shard_style')}）"
          + (f" · {info.get('model_type')} {info.get('layers', '?')}层/{info.get('experts', '?')}专家" if info.get("model_type") else ""))
    if info.get("layout") == "missing":
        sys.exit(f"checkpoint 目录不存在: {ckpt}")
    if not info.get("basalt_ok"):
        why = {
            "compressed-tensors": "compressed-tensors/llm-compressor 布局（weight_packed + weight_global_scale），basalt 读不了",
            "layer-experts": "分片名是 layer-NNNNN-experts-*.safetensors，basalt 要 model-NNNNN-of-NNNNN.safetensors",
            "none": "目录里没有 safetensors 分片",
            "unknown": "读不到分片张量名，无法确认布局",
        }.get(info.get("layout"), "布局未知")
        sys.exit(f"该 checkpoint basalt 不兼容：{why}；换 NVIDIA ModelOpt 布局（model-NNNNN-of-NNNNN + weight/weight_scale/weight_scale_2）的仓库")
    if os.path.exists(out):
        print(f"输出已存在，跳过转换: {out}")
        return
    # --sections-from + --checkpoint 路径下 dense 默认 Q6_K；--dense-q8-0 切 Q8_0。
    # --nvfp4/--dense-q6k 属于 hy4flash 路径，在这里是 no-op，不要再带。
    cmd = ["python3", CONVERT, "--sections-from", a.base, "--checkpoint", ckpt]
    if a.dense_q8: cmd.append("--dense-q8-0")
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
