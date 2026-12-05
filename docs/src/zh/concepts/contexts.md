---
title: "上下文"
description: "选择所需的上下文来访问 GPUI 状态和服务。"
---

# 上下文

使用回调的 `cx` 参数访问实体和应用服务。如果回调需要处理窗口，通常还会
同时收到 `window`。

## `App` {#app}

使用根上下文 `App` 创建实体、打开窗口、注册按键绑定，或访问应用级状态和
服务。传给 `Application::run` 的回调会接收 `&mut App`。

## `Context<T>` {#entity-context}

使用 `Context<T>` 通知观察者、发送事件，或为实体注册监听器。当你构建或更新
类型为 `T` 的实体，或渲染该类型的视图时，会收到 `&mut Context<T>`。

如果不需要特定于实体的上下文，请在函数签名中使用 `&App` 或 `&mut App`。
`Context<T>` 可以解引用为 `App`，因此你可以传入相应的借用，将 `Context<T>`
用于这两种签名。

## `Window` {#window}

使用 `Window` 访问窗口的焦点和输入状态。`Window` 不是上下文。如果函数还需要
访问应用状态，请单独传入 `cx`，并将 `window` 放在第一位，以符合 GPUI 的回调
签名。如果以后需要访问窗口，请调用 `WindowHandle::update` 并传入 `cx`。

## `AsyncApp` 和 `AsyncWindowContext` {#async-contexts}

使用 `cx.spawn` 在异步闭包中接收 `&mut AsyncApp`。如果任务还需要访问当前窗口，
请从 `Context<T>` 调用 `cx.spawn_in(window, ...)`，以接收
`&mut AsyncWindowContext`。

你可以在多个 `.await` 之间保留任意一种异步上下文。需要访问 `App` 或 `Window`
时，请在简短的同步回调中借用它们。请处理窗口操作返回的错误：任务等待期间，
窗口可能已经关闭。

## 选择上下文 {#choose-a-context}

| 上下文或参数         | 获取位置                                          | 可以执行的操作                           |
| -------------------- | ------------------------------------------------- | ---------------------------------------- |
| `App`                | 应用启动和应用级回调                              | 打开窗口、读取和更新实体、访问应用级状态 |
| `Context<T>`         | 实体构建、更新和渲染                              | 访问 `App`、通知观察者、发送事件         |
| `Window`             | 渲染、输入回调和窗口更新                          | 访问窗口状态、管理焦点                   |
| `AsyncApp`           | `cx.spawn`                                        | 在 `.await` 之后返回应用状态             |
| `AsyncWindowContext` | 在 `Context<T>` 上调用 `cx.spawn_in(window, ...)` | 在 `.await` 之后返回应用状态和窗口状态   |

## 使用内层 `cx` {#use-the-inner-cx}

当你调用 `entity.update(cx, |state, cx| ...)` 或
`window_handle.update(cx, |view, window, cx| ...)` 时，请使用传入闭包的 `cx`。
外层 `cx` 已经被更新调用借用。将两个参数都命名为 `cx`，可以借助 Rust 的变量
遮蔽机制，让调用直接作用于当前上下文。

在[输入示例][input]中，`window` 最初是 `WindowHandle`。进入回调后，`window`
变成借用的 `Window`，而 `cx` 是根视图的 `Context<InputExample>`：

```rust
{{#include ../../../../crates/gpui/examples/input.rs:814:819}}
```

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
