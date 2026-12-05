---
title: Web
description: 在浏览器中运行 GPUI 示例，并提供支持多线程的 WebAssembly 构建。
---

# Web

GPUI 应用以 WebAssembly 形式在浏览器中运行。请使用支持 WebGPU 或 WebGL2 的浏览器。

## 运行示例画廊 {#run-the-gallery}

安装 [rustup](https://rustup.rs/) 和 [Trunk](https://trunkrs.dev/)，然后从 GPUI 仓库根目录运行以下命令：

```sh
cd crates/gpui_web/examples/hello_web
trunk serve
```

打开[本地示例画廊](http://localhost:8080/)，然后选择 **Hello world**。当你编辑源代码时，Trunk 会重新构建示例并刷新页面。

## 提供多线程构建 {#serve-a-multithreaded-build}

示例画廊中的 worker 通过 `SharedArrayBuffer` 共享 WebAssembly 内存。浏览器要求安全上下文和跨源隔离。Trunk 会在 localhost 上设置所需的响应头。当你自行托管示例画廊时，请通过 HTTPS 提供服务，并配置服务器以发送：

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

如果 worker 无法启动，请在浏览器控制台中检查 `window.crossOriginIsolated`。它的值应为 `true`。如果不是，请先检查页面的响应头，再调试 Rust 代码。
