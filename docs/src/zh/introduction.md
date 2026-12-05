---
title: "简介"
description: "找到第一个 GPUI 示例，并了解它支持哪些平台。"
---

# 简介

GPUI 是用于 Rust 的 GPU 加速 UI 框架，用来构建 Zed 和 Delta。
在[快速入门](./quick-start.md)中，你会构建一个显示计数器并响应点击的 view。
Rust 代码保存计数，并描述要绘制的 element。GPUI 负责布局、绘制和输入分发。

![Zed 的命令面板打开在编辑器上方，二者均由 GPUI 渲染](https://zed.dev/img/features/command-palette.jpg)

|        | 状态                                             |
| ------ | ------------------------------------------------ |
| 平台   | macOS、Windows、Linux 和 Web。iOS 处于实验阶段。 |
| 许可证 | Apache-2.0                                       |
| 版本   | 1.0 之前。发布版本可能包含破坏性变更。           |
| Rust   | 最新稳定版                                       |

## 从这里开始 {#start-here}

- [快速入门](./quick-start.md)：打开窗口、渲染文本，然后处理点击。
- [核心概念](./concepts/overview.md)：了解状态、view 和输入如何协同工作。
- [示例图库](./examples.md)：找到文本输入、滚动、动画或其他功能的可运行示例。

如果遇到问题，请在 Discord 的 `#gpui` 频道提问。请附上你的操作系统、
crate 版本，以及能复现问题的最小程序。要报告 bug 或帮助改进本书，请参阅
[为 GPUI 做贡献](./contributing.md)。
