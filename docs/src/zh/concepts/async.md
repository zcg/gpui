---
title: 异步与后台工作
description: 在 UI 线程之外运行任务，用结果更新 view，并控制任务的生命周期。
---

# 异步与后台工作

在后台执行器上运行阻塞式 I/O 或耗时计算，使 GPUI 能够持续绘制和处理输入。
在前台任务中等待结果，然后更新 view。

[测试示例][testing] 使用前台任务来设置并重新加载计数器。从仓库根目录运行：

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example testing
```

点击 **Load** 将计数设置为 `100`，再点击 **Reload** 增加 `50`。
这些任务通过修改计数来模拟加载，不执行 I/O。

```rust
{{#include ../../../../crates/gpui/examples/testing.rs:56:77}}
```

## 从前台任务等待后台工作 {#await-background-work}

使用 `cx.spawn(...)` 在与 GPUI 渲染和访问 entity 相同的前台线程上运行任务。
当任务在 `.await` 处挂起时，其他工作可以继续执行。同步计算和阻塞式 I/O
仍会阻塞该线程。

从 `Context<T>` 创建任务时，你的闭包会接收 `this: WeakEntity<T>` 和
`cx: &mut AsyncApp`。弱句柄不会让 entity 保持存活。在 `.await` 点之间应保留
`AsyncApp`，而不是借用 `App` 或 `Context<T>`。从 `App` 创建任务时，
只会接收到 `cx`。如果之后需要访问窗口，请在 `Context<T>` 上使用
`cx.spawn_in(window, ...)`，以接收 `AsyncWindowContext`。

在作用域中引入 `gpui::AppContext` 后，使用 `cx.background_spawn(...)`
在后台执行器上运行任务。future 及其结果都必须是 `Send + 'static`，
因此请传递自有数据，而不是 UI 借用。同一文件中的模拟网络测试会将客户端克隆到
后台任务中，发送一个增量，而不访问 UI 状态：

```rust
{{#include ../../../../crates/gpui/examples/testing.rs:455:465}}
```

该任务发送一条消息后便会分离。如果你需要它的结果，请从前台闭包中等待该后台任务，
然后调用 `this.update(...)` 应用结果，并调用 `cx.notify()` 安排重绘。
如果 entity 已不存在，弱更新会返回错误。

## 保留或取消任务 {#task-lifetime}

这些创建任务的方法会返回 `Task<T>`，它是一个产生结果的 future。丢弃任务会取消
尚未完成的工作。请根据需求决定任务的保留时长：

- 当调用方需要知道任务已完成或需要其结果时，等待该任务。异步测试会在检查计数前
  等待 `load(cx)`。
- 当所属 entity 应控制任务的生命周期时，将其存储在字段中。替换该字段或丢弃
  entity 都会丢弃所存储的任务。
- 当工作应在没有存储句柄的情况下继续，且你不需要其结果时，调用 `.detach()`。
  `reload(cx)` 会在返回前分离其任务。对于 `Task<Result<T, E>>`，如果只需记录失败，
  请引入 `gpui::TaskExt` 并调用 `.detach_and_log_err(cx)`。要在 UI 中显示失败，
  请改为处理错误并更新 view。

> **注意：** 取消不会中断已经在后台 future 中运行的同步代码，也不会撤销它已经
> 产生的副作用。

## 使用计时器等待 {#timers}

使用 `cx.background_executor().timer(duration).await` 来等待，而不会阻塞，
即使在前台线程上也是如此。避免在前台线程使用 `std::thread::sleep`：
GPUI 在等待期间无法处理输入或绘制。有关使用测试时钟驱动同一计时器的信息，
请参阅[测试中的执行器计时器](./testing.md#use-executor-timers)。

[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
