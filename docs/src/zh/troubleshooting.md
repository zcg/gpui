---
title: 故障排查
description: 解决常见的 GPUI 构建、窗口和文本渲染问题。
---

# 故障排查

## macOS 上文本占用空间但不显示 {#missing-macos-glyphs}

在 `Cargo.toml` 中为 `gpui-pre-platform` 启用 `font-kit`，然后重新运行应用。
如果不启用，回退文本系统会布局文本，但不会绘制字形。

## Linux 上没有窗口出现 {#no-linux-window}

1. 为你的桌面会话启用对应的
   [`gpui-pre-platform` 功能特性](./platforms/linux.md#gpui-platform-features)。
2. 为该后端安装 [Linux 系统软件包](./platforms/linux.md#system-dependencies)。
3. 在桌面会话的终端中重新运行应用。Wayland 请检查 `WAYLAND_DISPLAY`，
   X11 请检查 `DISPLAY`。仅设置变量并不能让 shell 访问显示服务器。

如果没有可用的显示后端，应用可能会以无头模式启动。

## macOS 上构建报告 Metal 或 Xcode 错误 {#metal-or-xcode-errors}

如果 `xcrun` 找不到 `metal` 或 `metallib`，请检查当前选择的 Xcode 开发者目录：

```sh
xcode-select --print-path
```

如果路径未指向完整的 Xcode 安装，请按照
[Xcode 设置步骤](./platforms/macos.md#system-dependencies)操作。独立的
Command Line Tools 不包含 GPUI 编译和链接 Metal 着色器所需的工具。

如果已选择完整 Xcode，但 `metal` 仍然失败，而你的 Xcode 版本单独提供 Metal
Toolchain，请安装它：

```sh
xcodebuild -downloadComponent MetalToolchain
```

如果下载因 Xcode 尚未完成设置而失败，请运行 `xcodebuild -runFirstLaunch`，
然后重试下载。

修复 Xcode 设置后，重新构建应用。

## 链接器找不到 Linux 库 {#linux-link-errors}

在构建错误中找到缺失的库，将其对应到
[发行版的软件包](./platforms/linux.md#system-dependencies)。安装开发包并重新构建。
运行时包可能不包含所需的头文件、`pkg-config` 元数据或链接器文件。
