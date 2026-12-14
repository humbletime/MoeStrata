# 图片预处理

在 `read_image` 执行前自动调用 `imgprep`：

- 等文件大小稳定（避免截图/下载还没写完）；
- 完整解码校验；
- 长边缩到 ≤1600 并转 PNG（DSH 附件上限 4,194,304 像素、单边 8192）；
- 用处理后的临时 PNG 替换 `file_path`。

`imgprep` 失败时（文件缺失、真损坏、一直没写完）不拦截，交给原工具报真实错误。这样 `INVALID_IMAGE` / `IMAGE_TOO_MANY_PIXELS` 不会再中断整轮。

依赖：`~/.local/bin/imgprep`（Pillow）。
