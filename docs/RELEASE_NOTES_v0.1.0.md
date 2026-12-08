# MoeStrata v0.1.0

首个公开版本：本地大模型部署、调优与对话桌面端。

## 亮点

- **桌面一体化**：Electron 外壳自动拉起内置 Rust 后端，安装即用；Windows 安装向导支持改安装目录、桌面快捷方式与卸载。
- **模型市场三源聚合**：HuggingFace、魔搭 ModelScope（公开 OpenAPI，无需登录）、GitHub 同屏浏览与筛选。
- **下载器**：16 连接分块、断点续传、15 秒无数据自动重连、国内源优先（魔搭 → hf-mirror → HF 直连）、记录持久化、一键打开目录。
- **推理引擎管理**：安装包下载/校验/更新，安装进度，引擎目录可迁移，已装/最新状态区分。
- **部署与调优**：最近下载模型快速部署、一键优化、深度调优、AI 辅助调参、实测报告。
- **Engram/PLE**：自动识别、下载、合并与重建。
- **格式转换**：HF ⇄ GGUF ⇄ .basalt / .ninfer，NVFP4 加速包。

## 下载

| 平台 | 文件 |
| --- | --- |
| Windows x64 | `MoeStrata-0.1.0-win-x64-setup.exe` |
| Linux x64 | `MoeStrata-0.1.0-linux-amd64.deb` / `MoeStrata-0.1.0-linux-x86_64.AppImage` |
| macOS | dmg/zip 由 macOS CI 构建（未签名） |

## 安装

- Windows：运行 setup，选择目录；模型默认在安装目录 `models\`。
- Linux：`sudo apt install ./MoeStrata-0.1.0-linux-amd64.deb` 或直接运行 AppImage。
- 一键脚本见 README。

## 许可证

**MoeStrata Personal Use License v1.0**：仅限个人学习、研究与个体非商业使用，禁止商用；分发/修改必须保留项目名 **MoeStrata**、作者 **humbletime** 与项目链接。商业授权请联系作者。

## 法律与免责

- 仅限个人学习、研究与个体非商业使用；商用需书面授权。
- 必须保留项目名 **MoeStrata**、作者 **humbletime** 与项目链接。
- 不附带任何第三方模型/引擎/商标授权；AI 输出需自行审核；与各厂商无隶属或背书关系。
- 完整条款见 `LICENSE`、`NOTICE`、`DISCLAIMER.md`。

## 已知问题

- Windows 安装包未签名，SmartScreen 会提示；`MoeStrata.exe` 自身 PE 图标仍为 Electron 默认，安装器与快捷方式已用 MoeStrata 图标。
- macOS 构建未签名/未公证，首次需右键打开。
- basalt/CUDA 相关能力以 Linux 为主，Windows/macOS 为实验支持。
