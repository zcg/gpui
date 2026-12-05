---
title: 快速入门
description: 打开一个 GPUI 窗口，并将其变成可交互的计数器。
---

# 快速入门

先打开一个显示“Hello, World!”的窗口，然后用一个可以通过点击按钮改变数值的
计数器替换这行问候语。

## 1. 创建项目 {#create-a-project}

安装[适用于你的操作系统的系统依赖](./installation.md#system-dependencies)，
然后创建一个 Rust 项目：

```sh
cargo new my-app
cd my-app
```

## 2. 添加 GPUI {#add-gpui}

### 从 crates.io 添加 {#from-crates-io}

将两个快照包都添加到 `my-app`：

```sh
cargo add gpui-pre gpui-pre-platform --features gpui-pre-platform/font-kit,gpui-pre-platform/wayland,gpui-pre-platform/x11
```

`gpui-pre` 和 `gpui-pre-platform` 是当前 GPUI 的快照包。crates.io 上旧的
`gpui` 包停留在 0.2.2，快照包则继续更新到 0.3.x。两个包的库名保持不变，因此
Rust 代码中仍然使用 `gpui` 和 `gpui_platform`。

`gpui` 提供 UI 类型，`gpui_platform` 将它们连接到你的操作系统。`font-kit` 在
macOS 上渲染文本；`wayland` 和 `x11` 让应用能在 Linux 上打开窗口。在 Windows
上，可以保留这三个功能特性全部启用。

### 从源码检出添加 {#from-source}

若要改用本地 GPUI 副本，请将 `gpui` 检出放在 `my-app` 旁边，并在
`my-app/Cargo.toml` 中使用路径依赖：

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.15", path = "../gpui/crates/gpui" }
gpui_platform = { package = "gpui-pre-platform", version = "0.3.15", path = "../gpui/crates/gpui_platform", features = ["font-kit", "wayland", "x11"] }
```

## 3. 编写 `main.rs` {#write-main}

用以下程序替换 `src/main.rs`：

```rust
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, SharedString,
    Styled, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

struct HelloWorld {
    text: SharedString,
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgb(0x505050))
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", self.text))
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| HelloWorld {
                        text: "World".into(),
                    })
                },
            )
            .expect("the app needs its main window to run");
            cx.activate(true);
        });
}
```

- `application()` 为你的平台创建 GPUI 应用。`run` 启动事件循环，并向启动闭包
  传入 `App` 上下文。
- `open_window` 创建窗口。它的回调使用 `cx.new` 创建作为根 view 的 `HelloWorld`
  entity。如果窗口无法打开，`expect` 会停止应用并说明原因。
- `Render` 描述 view 显示的内容。这里，`div()` 创建一个填满窗口的 element，
  并让一个设置了样式的文本子元素居中。

该程序改编自 GPUI 的
[`hello_world.rs`](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/hello_world.rs)
示例，用于独立桌面应用。

## 4. 运行 {#run-it}

```sh
cargo run
```

窗口会打开，显示在灰色背景上居中的“Hello, World!”。关闭窗口即可停止应用。
如果窗口无法打开，请参阅[故障排查](./troubleshooting.md)。

![示例窗口在灰色背景上居中显示“Hello, World!”。](../assets/quick-start.png)

## 5. 使其可交互 {#make-it-interactive}

用以下程序替换 `src/main.rs` 的全部内容，然后再次运行 `cargo run`：

```rust
use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Render, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions, div, px, rgb,
    size,
};
use gpui_platform::application;

struct Counter {
    count: i32,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e2e))
            .size_full()
            .justify_center()
            .items_center()
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(0xcdd6f4))
                    .child(self.count.to_string()),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("decrement")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .on_click(cx.listener(|counter, _, _, cx| {
                                counter.count -= 1;
                                cx.notify();
                            }))
                            .child("−"),
                    )
                    .child(
                        div()
                            .id("increment")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .on_click(cx.listener(|counter, _, _, cx| {
                                counter.count += 1;
                                cx.notify();
                            }))
                            .child("+"),
                    ),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(300.0), px(200.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Counter { count: 0 }),
            )
            .expect("the app needs its main window to run");
            cx.activate(true);
        });
}
```

点击 **+** 将计数从 `0` 变成 `1`，再点击 **−** 将其恢复到 `0`。

计数在多次渲染之间保持不变，因为 `count` 属于 `Counter` entity。每个按钮都有
ID，因此可以处理点击。`cx.listener` 让处理函数能够访问计数器，从而修改 `count`
并调用 `cx.notify()` 重绘 view。

该程序改编自
[`testing.rs`](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs)
中的点击计数器，去掉了键盘快捷键、异步加载和测试设置。
