---
title: 安装
description: 设置 Rust，将 GPUI 添加到项目中，并运行第一个窗口。
---

# 安装

安装 Rust 和操作系统依赖，然后将 GPUI 添加到项目中。

## 环境要求 {#requirements}

如果尚未安装 [rustup](https://rustup.rs/)，请先安装，然后更新到最新的稳定版
Rust 并将其设为默认工具链：

```sh
rustup update stable
rustup default stable
```

## 系统依赖 {#system-dependencies}

- [macOS](./platforms/macos.md#system-dependencies)：安装并选择 Xcode，以使用
  Metal 着色器工具。
- [Windows](./platforms/windows.md#system-dependencies)：为 Rust MSVC 工具链安装
  MSVC C++ 构建工具和 Windows SDK。
- [Linux](./platforms/linux.md#system-dependencies)：为你的后端安装本机开发包，
  并安装图形驱动。

## 添加 crate {#add-the-crates}

在项目目录中，使用桌面平台功能添加两个快照包：`gpui-pre` 和
`gpui-pre-platform` 会跟随当前 GPUI；crates.io 上旧的 `gpui` 包停留在 0.2.2。

```sh
cargo add gpui-pre gpui-pre-platform --features gpui-pre-platform/font-kit,gpui-pre-platform/wayland,gpui-pre-platform/x11
```

在独立应用中使用 `gpui_platform::application()` 选择操作系统的本机后端。
如果你编写的库把应用启动交给调用方，请只依赖 `gpui-pre` 来获得应用、窗口和 UI API。

若要改用本地 GPUI 副本，请按照[源码检出说明](./quick-start.md#from-source)操作。

## `gpui-pre-platform` 功能特性 {#platform-features}

如果只面向一个操作系统，请仅启用需要的功能特性：

| 操作系统 | 功能特性                | 说明                        |
| -------- | ----------------------- | --------------------------- |
| macOS    | `font-kit`              | 绘制文本字形所必需。        |
| Windows  | 无                      | 使用 Win32 和 DirectWrite。 |
| Linux    | `wayland`、`x11` 或两者 | 显示窗口所必需。            |

可选功能特性：

- `screen-capture` 启用 GPUI 的屏幕捕获 API，并在可用时启用平台实现。
- `inspector` 启用 GPUI 的 element 检查器。
- `test-support` 启用 GPUI 的测试 API。

## 验证安装 {#verify-the-installation}

在项目中使用[快速入门示例](./quick-start.md#write-main)。在项目目录中运行
`cargo run`，确认窗口能够打开并显示文本。
