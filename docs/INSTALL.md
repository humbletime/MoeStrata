# 安装说明

## Linux

- AppImage：`chmod +x MoeStrata-*.AppImage && ./MoeStrata-*.AppImage`
- deb：`sudo apt install ./MoeStrata-*.deb`
- 一键脚本会安装到 `~/.local/bin/moestrata`。

## Windows

- 下载 `MoeStrata-*-win-*.exe`（NSIS），按向导安装。
- 或 zip 解压后直接运行 `MoeStrata.exe`。

## macOS

- dmg 拖入 Applications。
- 未签名版本首次打开：右键 → 打开，或 `xattr -dr com.apple.quarantine /Applications/MoeStrata.app`。

## 数据目录

- `MOESTRATA_HOME` 未设置时：
  - Linux：`/data/apps/moestrata`（存在时）或 `~/.local/share/moestrata`
  - macOS：`~/Library/Application Support/MoeStrata`
  - Windows：`%APPDATA%\MoeStrata`
- 模型目录可在「下载 → 设置 → 更改」里迁移。
