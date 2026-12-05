---
title: Windows
description: 在 Windows 上配置 MSVC 和 Windows SDK，以构建和运行 GPUI 应用。
---

# Windows

安装 MSVC C++ 构建工具和 Windows SDK，以构建 GPUI 应用。

## 支持的版本 {#supported-versions}

在你计划支持的最旧 Windows 版本上测试应用。用于构建的 Windows SDK 版本并不代表最低运行时版本。

## 系统依赖 {#system-dependencies}

1. 使用 [Visual Studio 安装程序](https://visualstudio.microsoft.com/downloads/)，在 Visual Studio 或 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 中安装**使用 C++ 的桌面开发**。选择适用于目标体系结构的 MSVC C++ 工具，以及 Windows 10 或 Windows 11 SDK。

   如果下载了 `vs_BuildTools.exe`，请在 PowerShell 中从下载文件夹运行以下命令来选择该工作负载：

   ```powershell
   .\vs_BuildTools.exe --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
   ```

2. 从开始菜单打开相应的**开发人员 PowerShell**或**本机工具命令提示符**，以便使用 MSVC 工具。
3. [安装或更新稳定版 Rust](../installation.md#requirements)，然后在开发者 shell 中检查当前工具链和链接器：

   ```sh
   rustc -vV
   where.exe link.exe
   ```

   `host` 行对于本机构建应显示 `x86_64-pc-windows-msvc` 或 `aarch64-pc-windows-msvc`。检查第一个 `link.exe` 结果是否位于 Visual Studio 或 Build Tools 的安装目录下，而不是 Git 或 MSYS 文件夹中。这些步骤不涵盖 GNU 工具链。

## `gpui-pre-platform` 功能特性 {#gpui-platform-features}

使用 `gpui-pre-platform` 时无需额外功能特性，即可获得 Win32 窗口、Direct3D 11 图形和 DirectWrite 文本。`font-kit` 在 Windows 上不起作用。

## 平台注意事项 {#platform-notes}

使用支持 Direct3D 11 的 GPU 和驱动程序。对于本机 `--release` 构建，GPUI 使用 Windows SDK 的 `fxc.exe` 来编译并嵌入着色器。默认调试构建在构建时不会使用 `fxc.exe`。

## 故障排查 {#troubleshooting}

- 如果 Cargo 找不到 `link.exe`，请确认已安装 C++ 工作负载，并重新打开开发者 shell。
- 如果发布版构建无法运行 `fxc.exe`，请确认 Windows SDK 包含它。即使 `fxc.exe` 不在 `PATH` 中，GPUI 也能在已安装的 SDK 中找到它。如果 GPUI 仍然找不到，请将 `GPUI_FXC_PATH` 设置为 `fxc.exe` 的完整路径。

有关一般构建错误，请参阅[故障排查](../troubleshooting.md)。
