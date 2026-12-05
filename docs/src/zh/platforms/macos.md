---
title: macOS
description: 在 macOS 上配置 Xcode 和 Metal，以构建和运行 GPUI 应用。
---

# macOS

安装 Xcode 以使用 Metal 着色器工具，并为 GPUI 应用启用文本渲染。

## 支持的版本 {#supported-versions}

选择可在开发机上运行的 Xcode 版本。GPUI 使用 Metal 进行渲染。其着色器构建目标为 macOS 12.0（Monterey），但此设置并不能确定独立的 GPUI 发布版所需的最低 macOS 版本。

## 系统依赖 {#system-dependencies}

[安装 Rust](../installation.md#requirements)，然后配置 Xcode：

1. 安装[完整的 Xcode](https://developer.apple.com/xcode/)，打开它，并在出现提示时安装 macOS 组件。
2. 如果尚未安装命令行工具，请安装：

   ```sh
   xcode-select --install
   ```

3. 选择完整的 Xcode，而不是独立的 Command Line Tools，然后接受许可协议。如果 Xcode 安装在其他位置，请调整路径：

   ```sh
   sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   ```

4. 确认 Xcode 可以运行 Metal 编译器，并能找到 Metal 库工具：

   ```sh
   xcrun --sdk macosx metal --version
   xcrun --sdk macosx --find metallib
   ```

## `gpui-pre-platform` 功能特性 {#gpui-platform-features}

在 `gpui-pre-platform` 上启用 `font-kit` 以绘制文本。

## 平台注意事项 {#platform-notes}

在 `gpui-pre-platform` 上启用 `runtime_shaders`，以便在渲染器启动时编译着色器，而不是在构建时使用 `metal` 和 `metallib`。你仍需要在运行时具备可用的 macOS 构建工具链和 Metal。

## 故障排查 {#troubleshooting}

- [构建时报告 Metal 或 Xcode 错误](../troubleshooting.md#metal-or-xcode-errors)
- [文本占用了空间，但没有显示](../troubleshooting.md#missing-macos-glyphs)
