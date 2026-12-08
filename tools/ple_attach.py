#!/usr/bin/env python3
"""把 Engram/PLE 记忆表分片并入现有 .basalt：只追加一个 `ple` 段并改 meta，
不重写其它段（与 basalt 的 --into 同一套 append_section，可撤销）。

    python3 ple_attach.py --pack MODEL.basalt --dir TABLE_DIR --undo-dir DIR [--workers 8]

TABLE_DIR 可以是：包含 ple-table/*.safetensors 的目录（下载目录），或直接放
model-*.safetensors + config.json 的 checkpoint 目录。
"""
import argparse
import json
import multiprocessing as mp
import os
import pathlib
import sys
import tempfile

BASE = "/data/apps/basalt/tools"
sys.path.insert(0, BASE)
sys.path.insert(0, BASE + "/convert")
from model_file import ModelFile, append_section  # noqa: E402
import checkpoint as C  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pack", required=True)
    ap.add_argument("--dir", required=True)
    ap.add_argument("--undo-dir", required=True)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--table-bin", help=argparse.SUPPRESS)   # 测试用：跳过生成
    ap.add_argument("--rows", type=int, default=0, help=argparse.SUPPRESS)
    a = ap.parse_args()

    m = ModelFile(a.pack)
    meta = json.loads(m.read("meta"))
    if "ple" in m.sections:
        raise SystemExit("包里已经有 ple 段")
    if not isinstance(meta.get("tensors"), dict):
        raise SystemExit("meta.tensors 缺失，不是可合并的包")

    if a.table_bin:
        rows = a.rows
        src = "provided"
        nbytes = os.path.getsize(a.table_bin)
        if rows <= 0:
            raise SystemExit("--table-bin 需要 --rows")
        table_path = a.table_bin
    else:
        src_dir = pathlib.Path(a.dir)
        shards = sorted(src_dir.glob("*.safetensors")) or sorted(src_dir.glob("ple-table/*.safetensors"))
        if not shards:
            raise SystemExit(f"{src_dir}: 没有 safetensors 分片")
        cfg = src_dir / "config.json"
        if not cfg.is_file():
            cfg = src_dir.parent / "config.json"
        work = pathlib.Path(tempfile.mkdtemp(prefix="ple-ck-", dir="/tmp"))
        # PleFp8 / PleNvfp4 只按张量名解析，config 仅用于通过 Checkpoint 的入口检查
        (work / "config.json").write_bytes(cfg.read_bytes() if cfg.is_file() else b"{}")
        for p in shards:
            os.symlink(p.resolve(), work / p.name)
        ple = C.ple_table(C.Checkpoint(str(work)))
        rows, nbytes, src = ple.rows, ple.nbytes, ple.conversion.get("src_type", "")
        table_path = str(pathlib.Path(tempfile.mkdtemp(prefix="ple-tbl-", dir="/tmp")) / "ple.bin")
        with mp.Pool(max(1, a.workers)) as pool, open(table_path, "wb") as f:
            for i, b in enumerate(ple.chunks(pool)):
                f.write(b)
                if i % 64 == 0:
                    print(f"  写出 {f.tell()}/{ple.nbytes} 字节", file=sys.stderr, flush=True)
        if os.path.getsize(table_path) != nbytes:
            raise SystemExit("生成的 PLE 表大小不对")

    old = meta["tensors"].get("per_layer_token_embd.weight")
    if old and old.get("shape") and len(old["shape"]) == 2 and old["shape"][1] != rows:
        raise SystemExit(f"行数不一致：包内 {old['shape']}，分片 {rows}")
    meta["tensors"]["per_layer_token_embd.weight"] = {
        "type": "Q8_0", "type_id": 8, "shape": [160, rows],
        "bytes": nbytes, "offset": 0, "section": "ple",
    }
    new_meta = json.dumps(meta, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    append_section(a.pack, "ple", table_path, new_meta, a.undo_dir)
    print(json.dumps({"ok": True, "rows": rows, "bytes": nbytes, "src": src}, ensure_ascii=False))


if __name__ == "__main__":
    main()
