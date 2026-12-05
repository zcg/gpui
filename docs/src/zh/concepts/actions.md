---
title: 动作与按键绑定
description: 将按键绑定到类型化的动作，在获得焦点的 view 中处理，并从代码中派发。
---

# 动作与按键绑定

将快捷键绑定到类型化的动作，然后在窗口中获得焦点的区域处理它。
[输入示例][input] 将 `Backspace` 绑定到一个修改 `TextInput` 中文本的动作。

从仓库根目录运行：

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example input
```

在输入框中键入文本，然后按 Backspace 删除前一个字符；也可以先选中文本，
再删除所选内容。

## 定义动作 {#define-actions}

```rust
{{#include ../../../../crates/gpui/examples/input.rs:19:37}}
```

对不带数据的动作，使用 `actions!`。这里它会生成单元结构体 `Backspace`，
并将其注册为 `text_input::Backspace`。如果处理函数需要数据，请使用 `Action`
derive。该 derive 要求实现 `Clone` 和 `PartialEq`。对于带字段的动作，
除非添加 `#[action(no_json)]`，否则还要求实现 `serde::Deserialize` 和
`schemars::JsonSchema`。标记为 `no_json` 的动作仍然可以在 Rust 中绑定到按键，
但无法从 JSON 提供其数据。

## 在 view 中处理动作 {#handle-actions}

```rust
{{#include ../../../../crates/gpui/examples/input.rs:639:675}}
```

在 element 上通过 `.on_action(...)` 注册处理函数。闭包中 action 参数的类型决定它
处理哪个动作。用 `cx.listener(...)` 包装处理函数，以使其能够可变地访问 view
及其 `Context<T>`。`Self::backspace` 接收 `&Backspace`，因此 GPUI 会为这个
动作调用它。

## 设置按键上下文 {#key-contexts}

输入示例设置了 `.key_context("TextInput")`，但其绑定并不要求该上下文。
[测试示例][testing] 使用 `.key_context("Counter")`，并用 `Some("Counter")`
绑定方向键，因此只有当 `Counter` 位于从窗口根节点到获得焦点的 element 的路径上时，
这些按键才会匹配。设置按键上下文不会设置焦点，也不会注册处理函数。

## 绑定按键并设置初始焦点 {#bind-keys}

```rust
{{#include ../../../../crates/gpui/examples/input.rs:757:771}}
```

在 `App` 上调用 `cx.bind_keys(...)` 来添加绑定。每个 `KeyBinding::new(...)`
接受一个按键或由空格分隔的按键序列、一个动作值，以及一个可选的上下文条件。
如果绑定不应要求按键上下文，请像输入示例那样使用 `None`。派发的动作
仍然需要对应的处理函数。

要让 view 初始获得焦点，请创建一个 `FocusHandle`，用 `.track_focus(...)`
将它附加到 element 上，并让它获得焦点。输入示例在打开窗口后调用
`window.focus(&view.text_input.focus_handle(cx), cx)`。如果快捷方式没有触发，
请检查通往获得焦点的 element 的路径是否与绑定匹配，以及该路径上是否包含处理函数。

## 理解派发顺序 {#dispatch-order}

当多个绑定都匹配时，GPUI 会先尝试最深的匹配。在同一深度，后定义的绑定优先。
没有上下文条件的绑定可在最深处参与匹配。如果某个动作没有消费事件，
GPUI 可以尝试下一个匹配的绑定。

当输入开始一个多键序列时，GPUI 可以在等待剩余按键的同时暂存已按下的按键。

使用 `.capture_action(...)` 在捕获阶段处理动作，此时事件从窗口根节点向获得焦点的
element 传递。随后动作会通过 `.on_action(...)` 处理函数向根节点冒泡。
冒泡处理函数默认会停止传播。在处理函数中调用 `cx.propagate()` 可让派发继续进行。

## 从代码派发动作 {#dispatch-from-code}

若要在调用时将动作派发给当前获得焦点的 element，请使用
`window.dispatch_action(Backspace.boxed_clone(), cx)` 将其加入队列。
若要在不改变焦点的情况下立即派发给某个已渲染的 element，请使用
`FocusHandle::dispatch_action`。例如，[窗口测试](./testing.md#simulate-input)
会将 `Increment` 派发到计数器的焦点句柄。这两种方法都不会查找按键绑定，
也不要求匹配的按键上下文。

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
