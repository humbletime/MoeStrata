# Contributing

1. Fork 并新建分支：`feat/xxx`、`fix/xxx`。
2. 后端：`cargo fmt --manifest-path backend/Cargo.toml`，`cargo check`。
3. 前端：`ui/index.html` 是单文件原生 JS；改完在应用里刷新验证。
4. 提交前跑 `./scripts/smoke.sh`。
5. PR 描述写清动机、行为变化和验证方式。

讨论请开 Issue；安全相关问题不要公开贴 token/密钥。
