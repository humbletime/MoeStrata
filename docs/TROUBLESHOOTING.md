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

## 6. 模型转 NVFP4：条件、文件与自动化边界

### 两条路线

| 路线 | 输入 | 工具 | basalt 能读？ |
| --- | --- | --- | --- |
| A. 现成 checkpoint | NVIDIA ModelOpt NVFP4 checkpoint | `convert.py --sections-from BASE --checkpoint CKPT --out OUT` | ✅ |
| B. 自量化 | BF16 原模型 + 校准数据 | ModelOpt / llm-compressor | 取决于布局 |

### checkpoint 必须满足的布局（已实测）

basalt 的 `tools/convert/checkpoint.py` 要求：

- 分片名 `model-NNNNN-of-NNNNN.safetensors`（或 `tensors/` 下的 FP4-Local 布局）；
- 专家张量 `model.language_model.layers.N.mlp.experts.K.{gate,up,down}_proj.weight`（U8 NVFP4 码）；
- 配套 `.weight_scale`（UE4M3，每 16 值）、`.weight_scale_2`（F32）、`.input_scale`；
- `config.json` 的 `model_type` / 层数 / 专家数与基础 `.basalt` 一致；
- 基础包的词表必须与 checkpoint 一致，否则直接报错。

实测对照：

- `nvidia/Qwen3.8-Flash-Next-NVFP4`：`model-of` + ModelOpt 布局 → ✅（48 层 / 512 专家，匹配 `Qwen3.8-FN-UD-Q4_K_XL.basalt`）
- `RadixArk/Qwen3.8-Flash-Next-NVFP4`：`layer-NNNNN-experts-*.safetensors` → ❌ basalt 找不到 `model-NNNNN-of-NNNNN` 分片
- `kenwaylabs/Qwen4-35B-A3B-NVFP4`（llm-compressor）：`weight_packed` + `weight_global_scale`，无 `weight_scale_2` → ❌

### convert.py 参数注意

`--sections-from` + `--checkpoint` 路径下：

- dense 默认 **Q6_K**，`--dense-q8-0` 切 Q8_0；
- `--nvfp4` / `--dense-q6k` 属于 hy4flash（BF16 GGUF + `--hf-dir`）路径，在这里是 no-op；
- 只允许 `--out --name --mtp-dense --dense-q8-0 --stream-shards --workers --force`。

### MoeStrata 的自动化

- `scripts/nvfp4_auto.py`：识别模型名 → HF 搜索 → **下载前探测仓库分片命名**（`model-of` / `layer-experts` / `fp4-local`）→ 下载 → 转换前再读 safetensors 头确认布局 → `convert.py`。
- `--check` 只检查布局；`--dry-run` 只看计划；`--yes` 全自动。
- 不兼容的 checkpoint 会在转换前直接退出并说明原因，不会白下载几十 GB。
- 自量化（路线 B）需要 `nvidia-modelopt`（PyPI 有）或 `llm-compressor`；llm-compressor 输出要加适配层才能给 basalt 用，16G 卡跑 35B/100B 量化也不现实，所以默认走路线 A。

## 7. 模型下载：不显示进度 / 假「完成」/ 断点续传不触发

**症状（2026-12-20 实例）**：下载 `Mistral-5-Nano-95B-A7B-Preview-MXFP4.basalt`（真实 54.0 GiB）只显示 1689 字节就变「完成」，无进度、不续传。

**真实原因链**（已全部修复）：
1. GitHub 加速镜像域名 `gh.llkk.cc` 过期被停放，对**任意路径**返回 `200 + 1689B Cloudflare 停放页 HTML`，测速反而被判「最快」。
2. 镜像拼接不分来源：GitHub 代理被硬拼到 `hf-mirror.com` 的 URL 上（`gh.llkk.cc/https://hf-mirror.com/...`）。
3. HEAD 探测失败时 `total=0`，单连接分支不校验 HTTP 状态码/Content-Type，把 HTML 写进目标文件后判「完成」。
4. 一旦判「完成」，UI 不再显示进度，也不给续传入口。

**修复后的行为**：
- GitHub 代理只对 GitHub 链接生效；hf-mirror/魔搭/HF 一律直连（`mirrorable()`）。
- 测速要求「响应是二进制且实拿 ≥512KB」，停放页/错误页直接 0 分剔除（`probe_one`）。
- 所有完成路径改名前做内容嗅探（`sniff_reject`）：HTML/错误页/过小文件一律拒收并置 `failed`，附原因。
- hf-mirror/魔搭/HF 走系统 curl：断线自动重试到 4 小时预算（指数退避 ≤90s），链路恢复自动 `-C -` 续传；UI 实时显示已重试次数与保留量。
- **直连不通时自动探测本地代理**（7890/7897/10809/1080/8118，优先下载设置里填的代理）；探测到可用代理就改走代理续传并补探总大小，任务显示「已自动改走代理 …」。

**hf-mirror 行为注意**：它会不定期在「302 直接转 HF CDN（可用）」和「308 甩回 huggingface.co（国内常不通）」之间切换；下载器持续重试即可等到可用窗口，不必手动干预。「换源」按钮会尝试魔搭同名仓库（有镜像时国内直连更快）。
