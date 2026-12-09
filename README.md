<p align="center">
  <img src="docs/icon.png" width="112" alt="MoeStrata">
</p>

<h1 align="center">MoeStrata</h1>
<p align="center"><b>本地大模型部署、调优与对话，一个桌面端全搞定</b></p>

<p align="center">
  <a href="https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-win-x64-setup.exe">
    <img alt="Windows 下载" src="https://img.shields.io/badge/Windows-立即下载-7c6cff?style=for-the-badge&logo=windows11">
  </a>
  <a href="https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-linux-amd64.deb">
    <img alt="Linux deb 下载" src="https://img.shields.io/badge/Linux-deb%20下载-4f8dff?style=for-the-badge&logo=linux&logoColor=white">
  </a>
  <a href="https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-linux-x86_64.AppImage">
    <img alt="Linux AppImage 下载" src="https://img.shields.io/badge/Linux-AppImage-5b8def?style=for-the-badge&logo=linux&logoColor=white">
  </a>
  <a href="https://github.com/humbletime/MoeStrata/releases/latest">
    <img alt="全部版本" src="https://img.shields.io/badge/全部版本-Releases-2b2b33?style=for-the-badge">
  </a>
</p>

<p align="center">
  <img alt="platform" src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-7c6cff">
  <img alt="license" src="https://img.shields.io/badge/license-Personal%20Use%20Only-7c6cff">
  <img alt="release" src="https://img.shields.io/github/v/release/humbletime/MoeStrata?color=7c6cff">
</p>

![MoeStrata 主界面](docs/screenshots/market.png)

## 为什么是 MoeStrata

把「找模型、下模型、配引擎、拉起来、调参数、聊天」原本分散在命令行和多个脚本里的流程，收进一个界面：模型市场三源聚合、下载队列可断点续传、引擎安装/更新有进度、实例一键部署、调优有实测报告。

## 功能

- **模型市场**：HuggingFace / 魔搭 ModelScope / GitHub 三源聚合，按用途、厂商、作者筛选；卡片直达仓库。
- **下载队列**：16 连接分块、断点续传、15 秒无数据自动重连；国内源优先级 魔搭 → hf-mirror → HF 直连；记录持久化、可打开目录。
- **推理引擎**：运行时 / 缓存 / 前端入口管理，安装包下载、更新、安装进度、引擎目录迁移。
- **本地模型**：实例注册、拉起/停止、健康检查、参数面板、一键优化 / 深度调优 / AI 深度调优。
- **Engram/PLE 记忆表**：识别、下载、合并、检测与重建。
- **格式转换**：HF ⇄ GGUF ⇄ `.basalt` / `.ninfer`，NVFP4 加速包。
- **对话**：本地网关 SSE 流式、首字/生成速度统计、高级只读工具。

<table>
<tr>
<td><img src="docs/screenshots/models.png" alt="本地模型"></td>
<td><img src="docs/screenshots/tune.png" alt="深度调优"></td>
</tr>
<tr>
<td align="center">本地模型实例与一键优化</td>
<td align="center">深度调优：候选、AI 辅助、记忆表</td>
</tr>
<tr>
<td><img src="docs/screenshots/downloads.png" alt="下载队列"></td>
<td><img src="docs/screenshots/deploy.png" alt="部署"></td>
</tr>
<tr>
<td align="center">下载队列与断点续传</td>
<td align="center">部署与最近下载</td>
</tr>
<tr>
<td><img src="docs/screenshots/engines.png" alt="推理引擎"></td>
<td><img src="docs/screenshots/chat.png" alt="对话"></td>
</tr>
<tr>
<td align="center">引擎安装 / 更新 / 进度</td>
<td align="center">本地对话与统计</td>
</tr>
</table>

## 下载安装

| 平台 | 安装包 | 说明 |
| --- | --- | --- |
| **Windows** | [MoeStrata-0.1.0-win-x64-setup.exe](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-win-x64-setup.exe) | 安装向导可选目录，默认 C 盘用户目录；含桌面/开始菜单快捷方式与卸载 |
| **Linux** | [.deb](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-linux-amd64.deb) / [.AppImage](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-linux-x86_64.AppImage) | `sudo apt install ./MoeStrata-*.deb` 或 `chmod +x *.AppImage && ./*.AppImage` |
| **macOS** | [.dmg (arm64)](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-mac-arm64.dmg) / [.zip](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-mac-arm64.zip) | 未签名；首次右键打开，或 `xattr -dr com.apple.quarantine` |

Windows 模型默认下载到安装目录的 `models\`（下载文件在 `models\downloads`），可用 `MOESTRATA_MODELS_DIR` 覆盖。

### 一键脚本

```bash
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/humbletime/MoeStrata/main/scripts/install.sh | bash

# Windows PowerShell
irm https://raw.githubusercontent.com/humbletime/MoeStrata/main/scripts/install.ps1 | iex
```

## 从源码运行

```bash
# 依赖：Rust 1.75+、Node.js 18+
cargo build --release --manifest-path backend/Cargo.toml
cd shell && npm install && npm start
```

后端默认监听 `127.0.0.1:8788`（`MOESTRATA_ADDR` 可改），数据目录 `MOESTRATA_HOME`；模型目录 `MOESTRATA_MODELS_DIR`。

## 打包

```bash
./scripts/package.sh                  # 当前平台
./scripts/build-windows-installer.sh  # Linux 上交叉编译 Windows 后端 + NSIS
```

CI：`.github/workflows/release.yml` 在 `v*` tag 上三平台构建并发布；`ci.yml` 做三平台 `cargo check` 和 Linux 冒烟测试。

## 目录

```
backend/   Rust + axum 服务（API、下载、调优、转换）
ui/        单页前端（原生 JS）
shell/     Electron 外壳与 electron-builder 配置
packaging/ Windows NSIS / macOS entitlements
tools/     basalt 包处理、PLE 合并脚本
scripts/   构建、打包、一键安装
```

## 许可证与署名

本项目**不是 OSI 开源许可**，采用 **MoeStrata Personal Use License v1.0**：

- ✅ 个人学习、研究、在自己机器上使用、为个人使用修改；
- ✅ 非商业分享，但必须保留署名与许可证；
- ❌ 任何商业用途（公司业务、收费服务、SaaS、咨询、捆绑、付费分发）；
- ❌ 删除或篡改项目名 `MoeStrata`、作者 `humbletime`、项目链接或版权声明。

任何副本/修改版都必须在源码、文档和应用「关于」界面保留：

> **MoeStrata** · by **humbletime** · https://github.com/humbletime/MoeStrata

遇到问题见 [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md)。

商业授权请联系 [humbletime](https://github.com/humbletime)。中文摘要见 [docs/LEGAL.md](docs/LEGAL.md)，以 [LICENSE](LICENSE) 英文全文为准。

## 免责声明

软件按“AS IS”提供；不附带任何第三方模型/引擎/商标的授权，模型许可与合规责任在使用者；与 Qwen、Meta、Hugging Face、ModelScope、Ollama、llama.cpp、NVIDIA 等无隶属或背书关系；AI 输出需自行审核；禁止违法、军事、监控、深度伪造等用途。

完整条款见 [DISCLAIMER.md](DISCLAIMER.md)（参考 Apache-2.0/MIT/Hugging Face/Ollama/LM Studio 等通行写法整理，不构成法律意见）。

## License

Personal Use Only，见 [LICENSE](LICENSE)、[NOTICE](NOTICE)、[DISCLAIMER.md](DISCLAIMER.md) 与 [docs/LEGAL.md](docs/LEGAL.md)。
