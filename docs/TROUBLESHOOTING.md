# 排错手册（Troubleshooting）

## 1. Agent / DSH 请求报 `CONTEXT_WINDOW_EXCEEDED`

**现象**

```
400 invalid_request_error
request exceeds the context window:
prompt (26310 tokens) + max tokens (107551) exceeds the context (131072)
```

即使网关把 `max_tokens` 改小，报错里仍显示客户端原始的大值。

**根因**

basalt 默认不会自动把 `max_tokens` 缩短到剩余窗口；Agent 客户端（如 DSH）会按模型
`131072` 申报一个很大的输出上限，引擎按“prompt + 原始 max_tokens”判断超窗。
这不是网关转发或 DSH 的问题。

**修复**

在 basalt 配置的 `engine` 段加入：

```json
"fit-max-tokens": true
```

MoeStrata 的 `engines.rs::basalt_config` 已默认写入该字段。已有实例需要
**停止 → 启动**一次以重新生成 `run/basalt_config.<id>.json`。

**验证**

- 直接请求引擎：`prompt 26k + max_tokens 107551` 返回 200。
- 经 MoeStrata 网关：同样返回 200。
- 网关保持原始转发逻辑，不再裁剪 prompt / 改写 max_tokens。

## 2. 调优基线失败

日志出现：

```
基线测速失败：error sending request for url (http://127.0.0.1:PORT/v1/chat/completions)
```

说明目标实例没有真正启动，不是参数问题。检查：

- `/api/instances` 中该实例 `alive` 与 `url`；
- 手动 `POST /api/instances/<id>/start` 后看返回；
- 端口是否被占用、模型是否 OOM。

调优现在会先 TCP 探测并自动拉起目标实例；启动失败会直接中止并写诊断日志。

## 3. 引擎下载 / 更新失败

- 分段下载失败会自动切单连接下载；仍失败才显示「重试更新」。
- 日志：`/data/apps/moestrata/engines/<id>/native-update.log`（Strata 官方更新器）
  或下载任务详情。
- Strata 请使用「官方引擎更新」，不要源码编译；它会走签名 feed、测试启动后再切换。

## 4. 诊断日志

- Web：监控 → 诊断日志。
- API：`GET /api/diagnostics`、`GET /api/diagnostics/export`。
- 系统日志：`journalctl --user -u moestrata.service -n 200`。
- 调优报告：`/data/apps/moestrata/tuning/*.json`。

## 5. 接入地址

- MoeStrata 网关：`http://127.0.0.1:8788/v1`（OpenAI 兼容）。
- 直连单实例：`http://127.0.0.1:<port>/v1`（如 Inkling 8084）。
- 两种方式都应带上 `"fit-max-tokens": true` 的引擎配置，否则大 `max_tokens` 仍可能超窗。
