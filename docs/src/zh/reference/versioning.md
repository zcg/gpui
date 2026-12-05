---
title: 版本管理与发布
description: 选择兼容的 GPUI crate，并检查破坏性变更。
---

# 版本管理与发布

请使用 `gpui-pre` 包来获得当前 GPUI。crates.io 上旧的 `gpui` 包停留在
0.2.2，而快照包持续更新到 0.3.x。升级前，请查看发布说明，了解你的应用
所使用的 API 有哪些变更。GPUI 尚未发布 1.0 版本，因此发布时可能引入
破坏性变更。在 [docs.rs](https://docs.rs/gpui-pre) 上查阅 API 时，请选择
`Cargo.lock` 中记录的版本。该链接默认打开最新发布版本。

## 解读版本号 {#version-numbers}

Cargo 版本号由三部分组成：主版本号、次版本号和补丁号。在 1.0 之前，Cargo
将不同的非零次版本号视为不兼容。例如，`Cargo.toml` 中的 `0.2` 允许使用
`0.2.x` 的补丁版本，但不允许 `0.3.0`。

## 升级桌面应用 {#upgrade}

`gpui-pre` 定义了 `App` 和 `Window` 等类型；`gpui-pre-platform` 提供为你
的操作系统构建的应用。两个包都使用库名 `gpui` 和 `gpui_platform`，因此
现有导入无需修改。请使用该发布版本指定的依赖组合，一起升级这些依赖项。
混用不兼容的 `gpui` 副本，可能会在一次构建中得到两个名为 `App` 的不同
Rust 类型。使用 `cargo tree -d` 检查是否存在重复版本。

## 查找发布版本 {#releases}

查看 [GPUI 仓库的发布页面](https://github.com/zed-industries/gpui/releases)
了解发布说明，并在
[crates.io](https://crates.io/crates/gpui-pre/versions)
上查看已发布的版本。
