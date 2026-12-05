---
title: 为 GPUI 做贡献
description: 报告问题并预览对 GPUI 文档的修改。
---

# 为 GPUI 做贡献

请在 [GPUI issue 跟踪器](https://github.com/zed-industries/gpui/issues)中报告
bug。请附上复现步骤、你的预期结果以及实际发生的情况。要提议修改框架，请遵循
[贡献指南](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md)。

## 修改文档 {#change-the-book}

编辑 `docs/src/` 中的章节前，请先阅读
[写作指南](https://github.com/zed-industries/gpui/blob/main/docs/AGENTS.md)。
章节内容来自 `crates/gpui/examples/` 中的框架示例。快速入门中的两个独立程序
可直接在 `docs/src/quick-start.md` 中编辑。

按照[文档设置说明](https://github.com/zed-industries/gpui/blob/main/docs/README.md)
操作，然后从仓库根目录预览修改：

```sh
cargo run --manifest-path docs/docs_preprocessor/Cargo.toml --bin gpui-docs -- serve
```

在预览中检查章节并访问其中的链接。从仓库根目录检查 Markdown 格式：

```sh
cd docs
npx prettier --check src/
```
