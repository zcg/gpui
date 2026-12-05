---
title: 测试
description: 测试 GPUI entity、模拟输入并复现失败。
---

# 测试

无需打开桌面窗口即可测试 entity 和窗口行为。使用 GPUI 的测试工具来模拟输入并
驱动异步工作，无需等待实际时间。

## 编写 GPUI 测试 {#write-a-gpui-test}

在 `gpui` 的开发依赖上启用 `test-support` 特性，并使用与应用相同的 GPUI 版本。
然后为测试添加 [`#[gpui::test]`][test-macro] 注解。该宏会为 `fn` 或 `async fn`
提供测试上下文，并注册一个可通过 `cargo test` 运行的标准 Rust 测试。

从仓库根目录运行[测试示例][testing-example]：

```sh
cargo test --manifest-path crates/gpui/Cargo.toml --example testing --features test-support
```

```rust
{{#include ../../../../crates/gpui/examples/testing.rs:233:255}}
```

## 选择测试上下文 {#choose-a-test-context}

使用 `TestAppContext` 测试不需要窗口的代码。在 `basic_testing` 中，`cx.new`
创建 entity，`update` 改变其状态，`read_with` 读取结果。测试会在第二次 `update`
中发出 `CounterEvent`。`Counter::new` 注册的订阅者会在 `update` 闭包返回后、
下一次断言前将计数改为 `999`。

使用 `VisualTestContext` 测试窗口行为或已渲染的 element。在测试中打开窗口后，
调用 `VisualTestContext::from_window(window.into(), cx)`。该可视化上下文的 `update`
方法会同时提供 `&mut Window` 和 `&mut App`。

## 模拟输入 {#simulate-input}

`test_counter_in_window` 通过计数器已渲染的焦点句柄派发 `Increment`，
并检查计数变为 `1`。这会测试 element 树中的动作路由，而不依赖按键绑定或
指针坐标。

```rust
{{#include ../../../../crates/gpui/examples/testing.rs:260:282}}
```

- 使用 `simulate_click` 同时测试命中检测和点击处理函数。
- 将空格分隔的按键传入 `simulate_keystrokes`，例如 `"enter escape"`，
  以测试按键绑定和焦点。
- 使用 `simulate_input` 在获得焦点的 element 中输入文本。

这些辅助函数在 GPUI 内部模拟输入。它们不会测试原生输入或屏幕阅读器集成。

## 运行排队的任务 {#run-queued-work}

在 `test_async_operations` 中，等待 `load` 会将计数设置为 `100`。
测试在更新后立即读取计数时，已分离的 `reload` 尚未运行。
`cx.run_until_parked()` 会驱动已就绪的工作，此后计数为 `150`。

```rust
{{#include ../../../../crates/gpui/examples/testing.rs:287:308}}
```

如果测试因 `Parking forbidden` 失败，请检查是否有 future 在等待调度器无法驱动的
工作，例如真实的网络 I/O。请优先用测试替身替换外部系统。使用 `PENDING_TRACES=1`
重新运行，以查看每个待处理任务的创建位置。

对于有意等待 GPUI 无法控制的工作的测试，请调用 `cx.executor().allow_parking()`。
在 `test_allow_parking` 中，这使测试能够等待从操作系统线程发送的值。

## 使用执行器计时器 {#use-executor-timers}

在 `TestAppContext` 中使用 `cx.executor().timer(duration)`，或在 `App` 中使用
`cx.background_executor().timer(duration)`，来安排一个可由 GPUI 测试时钟驱动的
计时器。在 `TestAppContext` 上调用 `cx.run_until_parked()` 以启动已就绪的任务而
不推进时间，然后调用 `cx.executor().advance_clock(duration)` 来推进时钟。

> **注意：** `VisualTestContext::run_until_parked()` 在可运行的工作耗尽后，
> 可能会推进到下一个 GPUI 计时器。在检查计时器边界时，请使用 `TestAppContext`，
> 将运行已就绪的工作与推进时间分开。

## 通过种子复现失败 {#reproduce-a-failure-by-seed}

使用多个种子运行测试，以检查不同的任务调度以及宏所提供的任何 `StdRng` 生成的
值。测试工具默认使用种子 `0` 运行一次。在示例中，
`test_counter_random_operations` 在属性中设置 `iterations = 10`，并接收一个
`StdRng` 来在递增和递减之间选择。设置 `ITERATIONS` 可以扫描更多种子，
无需编辑测试：

```sh
ITERATIONS=20 cargo test --manifest-path crates/gpui/Cargo.toml \
  --example testing --features test-support test_counter_random_operations
```

如果扫描报告 `failing seed: 7`，请使用该种子和一次迭代重新运行同一测试：

```sh
SEED=7 ITERATIONS=1 cargo test --manifest-path crates/gpui/Cargo.toml \
  --example testing --features test-support test_counter_random_operations -- --nocapture
```

在 PowerShell 中，请在运行 Cargo 命令前使用 `$env:SEED = "7"` 和
`$env:ITERATIONS = "1"` 设置这些变量。

[test-macro]: https://docs.rs/gpui-pre/latest/gpui/attr.test.html
[testing-example]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
