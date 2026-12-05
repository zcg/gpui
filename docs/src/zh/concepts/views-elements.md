---
title: "视图与元素"
description: "在 GPUI 元素树中构建界面、设置样式并处理输入。"
---

# 视图与元素

使用视图（view）根据跨帧保留的状态绘制 UI。在 `render` 中，根据当前状态构建
元素（element）树。GPUI 负责布局和绘制这棵树，并将输入路由给对应的处理函数。

## 使用 `Render` 渲染视图 {#render-a-view}

[输入示例][input]绘制了一个 `TextInput` 视图。它的 `render` 方法构建了输入框
的元素树、输入处理函数，以及负责绘制文本的自定义元素。

```rust
{{#include ../../../../crates/gpui/examples/input.rs:639:675}}
```

视图是其类型实现了 `Render` 的 `Entity<T>`。它的 `render` 方法接收 `&mut self`、
GPUI 正在绘制的窗口，以及该实体的 `Context<T>`。`TextInput` 将内容和选区保存在
视图上。`TextElement` 从 `cx.entity()` 获取句柄，以便在布局和绘制期间访问同一份
状态。

## 使用 `RenderOnce` 构建组件 {#render-once}

[数据表示例][data-table]为每个渲染的行构建一个 `TableRow` 组件。每一行接收一个
索引和一份共享的行情数据。

```rust
{{#include ../../../../crates/gpui/examples/data_table.rs:143:147}}
```

```rust
{{#include ../../../../crates/gpui/examples/data_table.rs:239:256}}
```

在构建元素树时构造的组件，请使用 `RenderOnce`。它的 `render` 方法消费 `self`，
并接收 `&mut App`，而不是特定于实体的上下文。请派生 `IntoElement`，这样你就可以
把组件直接传给 `.child(...)`，或从 `uniform_list` 的条目构建器中返回行，
就像表格示例这样。必须在渲染后保留的状态应保存在视图或其他实体中，组件需要的
值则通过字段传入。

## 为 `div` 设置样式并添加子元素 {#style-a-div}

`div()` 是通用容器。链式调用 `.flex()`、`.flex_row()` 和 `.px_2()` 等 Tailwind
风格的方法来设置布局和间距。使用 `.child(...)` 添加一个子元素，就像
`TextInput` 处理 `TextElement` 那样；使用 `.children(...)` 添加多个子元素，
就像 `TableRow` 处理各单元格那样。

使用 `.when(condition, ...)` 在条件为真时应用构建器变更；如果变更需要可选值，
请使用 `.when_some(option, ...)`。

## 使用 `cx.listener` 处理输入 {#handle-input}

输入处理函数通常接收事件、`&mut Window` 和 `&mut App`。用 `cx.listener(...)`
包装它，即可为视图接收 `&mut T` 和 `&mut Context<T>`，就像 `TextInput` 处理鼠标和动作事件那样。要附加 `.on_click(...)` 处理函数，请先为 `div` 指定 `.id(...)`。
当更新影响 UI 时，请调用 `cx.notify()`。

## 何时编写自定义 `Element` {#custom-element}

请优先使用内置元素和 `RenderOnce` 组件。当需要以这些构建器不支持的方式控制
布局、预绘制或绘制时，请实现
[`Element`](https://docs.rs/gpui-pre/latest/gpui/trait.Element.html)。`TextElement`
负责塑造并绘制输入框中的文本，还负责绘制选区和光标。

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
[data-table]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/data_table.rs
