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
  <img alt="license" src="https://img.shields.io/badge/license-MIT-blue">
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
<td><img src="docs/screenshots/deploy.png" alt="部署"></td>
<td><img src="docs/screenshots/engines.png" alt="推理引擎"></td>
</tr>
<tr>
<td align="center">部署与最近下载</td>
<td align="center">引擎安装 / 更新 / 进度</td>
</tr>
</table>

## 下载安装

| 平台 | 安装包 | 说明 |
| --- | --- | --- |
| **Windows** | [MoeStrata-0.1.0-win-x64-setup.exe](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-win-x64-setup.exe) | 安装向导可选目录，默认 C 盘用户目录；含桌面/开始菜单快捷方式与卸载 |
| **Linux** | [.deb](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-linux-amd64.deb) / [.AppImage](https://github.com/humbletime/MoeStrata/releases/download/v0.1.0/MoeStrata-0.1.0-linux-x86_64.AppImage) | `sudo apt install ./MoeStrata-*.deb` 或 `chmod +x *.AppImage && ./*.AppImage` |
| **macOS** | [Releases](https://github.com/humbletime/MoeStrata/releases/latest) | dmg/zip 由 macOS CI 构建，未签名；首次右键打开 |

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

## 关于开源与防篡改

代码 MIT 开源，**不做加密**：Electron 的 `app.asar` 和前端 JS 都能解包，Rust 后端也只是编译产物，本地加密只能增加一点逆向成本。可控的是：

- **品牌**：名称/图标保留商标权利（见 NOTICE），fork 必须换名换标。
- **构建可信**：官方 Release 附 SHA256；正式分发可加 Windows 代码签名 / macOS 公证。
- **许可证**：若希望衍生网络服务回馈代码，可改用 AGPL-3.0。

## License

MIT，见 [LICENSE](LICENSE) 与 [NOTICE](NOTICE)。
