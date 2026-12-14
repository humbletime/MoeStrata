#!/usr/bin/env python3
"""DSH 的本地 RAG MCP 服务器：把文档/代码索引进 SQLite FTS5（trigram），按关键词+BM25 检索。

工具：
  rag_index(path[, max_mb])   索引一个目录或文件（默认 .md/.txt/.py/.js/.ts/.json/.rs/...）
  rag_search(query[, k][, path]) 检索最相关片段
  rag_stats                   看索引统计

协议：MCP stdio（每行一条 JSON-RPC 2.0），日志只走 stderr。
"""
import json, os, re, sqlite3, sys, time

DB = os.environ.get("MOESTRATA_RAG_DB") or os.path.expanduser("~/.cache/moestrata-rag/rag.db")
TEXT_EXT = {".md", ".txt", ".rst", ".py", ".js", ".jsx", ".ts", ".tsx", ".json", ".yaml", ".yml",
            ".toml", ".rs", ".css", ".html", ".htm", ".sh", ".c", ".h", ".cpp", ".hpp", ".java",
            ".go", ".sql", ".csv", ".ini", ".conf", ".org", ".tex"}
SKIP_DIRS = {".git", "node_modules", "target", "dist", "build", "__pycache__", ".cache", ".venv", "venv",
             ".next", ".idea", ".vscode", "screenshots", "backups"}


def log(*a):
    print(*a, file=sys.stderr, flush=True)


def db():
    os.makedirs(os.path.dirname(DB), exist_ok=True)
    c = sqlite3.connect(DB, timeout=30)
    c.execute("PRAGMA journal_mode=WAL")
    c.execute("CREATE VIRTUAL TABLE IF NOT EXISTS chunks USING fts5(path, chunk, tokenize='trigram')")
    c.execute("CREATE TABLE IF NOT EXISTS files(path TEXT PRIMARY KEY, mtime REAL, chunks INTEGER, bytes INTEGER)")
    return c


def chunks_of(text, size=1200, overlap=200):
    text = text.replace("\r\n", "\n")
    if len(text) <= size:
        return [text]
    out, i = [], 0
    while i < len(text):
        out.append(text[i:i + size])
        i += size - overlap
    return out


def index_path(path, max_mb=8):
    path = os.path.abspath(os.path.expanduser(path))
    if not os.path.exists(path):
        return f"路径不存在: {path}"
    files = []
    if os.path.isfile(path):
        files = [path]
    else:
        for root, dirs, names in os.walk(path):
            dirs[:] = [d for d in dirs if d not in SKIP_DIRS and not d.startswith(".")]
            for n in names:
                if n.startswith("."):
                    continue
                if os.path.splitext(n)[1].lower() in TEXT_EXT:
                    files.append(os.path.join(root, n))
    c = db(); ok = 0; total_chunks = 0; skipped = 0
    for f in files:
        try:
            sz = os.path.getsize(f)
            if sz > max_mb * 1024 * 1024:
                skipped += 1; continue
            with open(f, "r", encoding="utf-8", errors="ignore") as fh:
                text = fh.read()
            if "\x00" in text[:2000]:
                skipped += 1; continue
            cs = [x for x in chunks_of(text) if x.strip()]
            c.execute("DELETE FROM chunks WHERE path=?", (f,))
            c.executemany("INSERT INTO chunks(path, chunk) VALUES (?, ?)", [(f, x) for x in cs])
            c.execute("INSERT OR REPLACE INTO files(path, mtime, chunks, bytes) VALUES (?,?,?,?)",
                      (f, os.path.getmtime(f), len(cs), sz))
            ok += 1; total_chunks += len(cs)
        except Exception as e:
            log("skip", f, e); skipped += 1
    c.commit(); c.close()
    return f"索引完成：{ok} 个文件 / {total_chunks} 个片段（跳过 {skipped}）；根目录 {path}；库 {DB}"


def _match_expr(query):
    terms = [t for t in re.split(r"\s+", query.strip()) if t]
    if not terms:
        return None
    return " AND ".join('"' + t.replace('"', '""') + '"' for t in terms)


def search(query, k=6, path_filter=""):
    query = (query or "").strip()
    if not query:
        return "空查询"
    k = max(1, min(int(k or 6), 20))
    c = db()
    out = []
    try:
        cond = ""
        args = []
        if path_filter:
            cond = " AND path LIKE ?"
            args.append("%" + path_filter + "%")
        # 1) FTS trigram（>=3 字的词效果最好）
        expr = _match_expr(query)
        if expr and all(len(t) >= 3 for t in re.split(r"\s+", query) if t):
            try:
                rows = c.execute(
                    f"SELECT path, snippet(chunks, 1, '…', '…', 12), bm25(chunks) FROM chunks WHERE chunks MATCH ?{cond} ORDER BY bm25(chunks) LIMIT ?",
                    [expr] + args + [k]).fetchall()
            except Exception:
                rows = []
            if not rows:
                expr_or = " OR ".join('"' + t.replace('"', '""') + '"' for t in re.split(r"\s+", query) if t)
                try:
                    rows = c.execute(
                        f"SELECT path, snippet(chunks, 1, '…', '…', 12), bm25(chunks) FROM chunks WHERE chunks MATCH ?{cond} ORDER BY bm25(chunks) LIMIT ?",
                        [expr_or] + args + [k]).fetchall()
                except Exception:
                    rows = []
        else:
            rows = []
        # 2) LIKE 回退（短词 / 中文两字）
        if not rows:
            like = "%" + query.replace("%", "").replace("_", "") + "%"
            rows = c.execute(
                f"SELECT path, substr(chunk, 1, 400), 0 FROM chunks WHERE chunk LIKE ?{cond} LIMIT ?",
                [like] + args + [k]).fetchall()
        for path, snip, score in rows:
            out.append({"path": path, "score": round(float(score), 4) if score else None,
                        "snippet": (snip or "").strip()[:1200]})
    finally:
        c.close()
    if not out:
        return "没有命中。先 rag_index 建索引，或换关键词。"
    return json.dumps({"query": query, "count": len(out), "results": out}, ensure_ascii=False, indent=1)


def stats():
    c = db()
    try:
        n = c.execute("SELECT COUNT(*) FROM chunks").fetchone()[0]
        f = c.execute("SELECT COUNT(*) FROM files").fetchone()[0]
        roots = [r[0] for r in c.execute("SELECT path FROM files ORDER BY path LIMIT 5")]
        return json.dumps({"db": DB, "files": f, "chunks": n, "sample_paths": roots}, ensure_ascii=False, indent=1)
    finally:
        c.close()


TOOLS = [
    {"name": "rag_index", "description": "把一个目录或文件索引进本地 RAG 数据库（增量覆盖同名文件）。适合文档、笔记、代码。",
     "inputSchema": {"type": "object", "properties": {
         "path": {"type": "string", "description": "要索引的目录或文件绝对路径"},
         "max_mb": {"type": "integer", "description": "单文件大小上限 MB，默认 8"}},
         "required": ["path"]}},
    {"name": "rag_search", "description": "在已索引内容里检索与问题最相关的片段（FTS5 BM25，支持中文 trigram）。",
     "inputSchema": {"type": "object", "properties": {
         "query": {"type": "string", "description": "检索词或问题"},
         "k": {"type": "integer", "description": "返回条数，默认 6"},
         "path": {"type": "string", "description": "可选：只搜路径包含该字符串的文件"}},
         "required": ["query"]}},
    {"name": "rag_stats", "description": "查看本地 RAG 索引的文件数/片段数/库路径。",
     "inputSchema": {"type": "object", "properties": {}}},
]


def call_tool(name, args):
    args = args or {}
    try:
        if name == "rag_index":
            return index_path(args.get("path", ""), int(args.get("max_mb") or 8))
        if name == "rag_search":
            return search(args.get("query", ""), int(args.get("k") or 6), args.get("path", ""))
        if name == "rag_stats":
            return stats()
        return f"未知工具: {name}"
    except Exception as e:
        return f"错误: {e}"


def reply(msg):
    sys.stdout.write(json.dumps(msg, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def handle(req):
    method = req.get("method")
    rid = req.get("id")
    params = req.get("params") or {}
    if method == "initialize":
        reply({"jsonrpc": "2.0", "id": rid, "result": {
            "protocolVersion": params.get("protocolVersion", "2024-11-05"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "moestrata-rag", "version": "1.0.0"}}})
    elif method == "notifications/initialized":
        pass
    elif method == "ping":
        reply({"jsonrpc": "2.0", "id": rid, "result": {}})
    elif method == "tools/list":
        reply({"jsonrpc": "2.0", "id": rid, "result": {"tools": TOOLS}})
    elif method == "tools/call":
        text = call_tool(params.get("name"), params.get("arguments"))
        reply({"jsonrpc": "2.0", "id": rid, "result": {
            "content": [{"type": "text", "text": text}], "isError": False}})
    else:
        if rid is not None:
            reply({"jsonrpc": "2.0", "id": rid, "error": {"code": -32601, "message": f"method not found: {method}"}})


def main():
    log("moestrata-rag MCP ready; db =", DB)
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
        except Exception:
            continue
        try:
            handle(req)
        except Exception as e:
            log("handle error", e)
            if req.get("id") is not None:
                reply({"jsonrpc": "2.0", "id": req["id"], "error": {"code": -32603, "message": str(e)}})


if __name__ == "__main__":
    main()
