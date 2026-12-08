# 发布流程

1. 更新版本号：
   - `shell/package.json` → `version`
   - `backend/Cargo.toml` → `version`
2. 本地验证：`./scripts/smoke.sh`，然后 `./scripts/package.sh`。
3. 提交并打 tag：

   ```bash
   git commit -am "release: v0.1.0"
   git tag v0.1.0
   git push origin main --tags
   ```

4. GitHub Actions `build-release` 会在 Ubuntu / Windows / macOS 上构建：
   - Linux：AppImage、deb
   - Windows：NSIS exe、zip
   - macOS：dmg、zip（未签名）
5. 在 Release 页面确认产物；`scripts/install.sh` / `install.ps1` 默认拉取 latest。

## 签名（可选）

- macOS：配置 `APPLE_ID` / `APPLE_APP_SPECIFIC_PASSWORD` / `CSC_LINK` 后去掉 `CSC_IDENTITY_AUTO_DISCOVERY=false`。
- Windows：配置 `CSC_LINK` / `CSC_KEY_PASSWORD` 做代码签名。
