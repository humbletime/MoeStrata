# 本地 RAG 知识库

通过 MCP 提供三个工具：

- `rag_index(path, max_mb?)`：把目录或文件索引进 `~/.cache/moestrata-rag/rag.db`（FTS5 trigram，支持中文）。
- `rag_search(query, k?, path?)`：按 BM25 返回相关片段（`path` 可限定目录）。
- `rag_stats()`：查看索引文件数与片段数。

## 用法

先索引你关心的目录，例如：

```
rag_index("/home/qianzhe/notes")
```

之后每次提问前自动或手动调用：

```
rag_search("NVFP4 checkpoint 条件", k=6)
```

## 限制

- 纯关键词 + BM25 检索，不做向量语义检索；同义改写的召回有限。
- 支持文本类扩展名（.md/.txt/.py/.js/.ts/.json/.yaml/.rs 等），单文件默认上限 8MB。
- 索引库在本地，不会上传。
