---
title: "实体与数据流"
description: "使用 GPUI 实体存储、共享和观察状态。"
---

# 实体与数据流

当应用的不同部分需要读取、更新或观察同一份状态时，请将状态存储在实体
（entity）中。GPUI 将状态保存在 `App` 中，管理其生命周期，并传递通知和事件。
保留一个 `Entity<T>` 句柄，并传入上下文（context）来访问状态。

[所有权示例][ownership]创建了两个 `Counter` 实体。第一个实体触发变更；第二个
实体将增量加倍，再把它加到自己的计数上。

```rust
{{#include ../../../../crates/gpui/examples/ownership_post.rs:24:42}}
```

## 创建实体 {#create-an-entity}

调用 `cx.new` 创建实体，并获得它的 `Entity<T>` 句柄。构造函数会接收新实体的
`Context<T>`。在这个例子中，第二个计数器使用自己的上下文订阅第一个计数器的
变更，并读取第一个计数器的初始值。

## 读取和更新状态 {#read-and-update-state}

传入 `&App` 调用 `counter.read(cx)`，借用当前状态。任何持有该实体句柄的人
读取到的都是同一份状态，而不是副本。

调用 `counter.update(cx, ...)` 修改状态。在闭包内，使用它接收到的
`&mut Counter` 和 `&mut Context<Counter>`。更新闭包运行期间，不要通过句柄
读取或更新同一个实体。

## 使用 `WeakEntity` 打破引用循环 {#weak-entity}

对于不应让目标保持存活的引用，例如子对象指回父对象的情况，请使用
`entity.downgrade()`。克隆 `Entity<T>` 会创建另一个强句柄，而不是复制状态。
如果两个实体互相持有对方的强句柄，那么即使应用的其他部分都释放了句柄，
它们仍然都会存活。

调用 `WeakEntity<T>::upgrade()` 获取强句柄；如果实体已被释放，则返回 `None`。
你也可以在弱句柄上调用 `update` 或 `read_with`，并在实体已不存在时处理错误。

## 观察状态变更 {#observe-state-changes}

当状态变更影响渲染，或需要通知观察者时，请调用 `cx.notify()`。GPUI 会使依赖
该实体的渲染失效，并在处理更新时运行通过 `cx.observe` 注册的回调。
`update` 内部的修改不会自动调用 `notify`。

如果监听器需要读取最新状态，而不是接收描述每次变更的数据，请使用
`cx.observe`。

## 发送类型化事件 {#send-typed-events}

如果监听器需要知道发生了什么，而不只是知道状态发生了变化，请使用事件。
在发送事件的类型上实现 `EventEmitter<Event>`，在其更新操作中调用
`cx.emit(event)`，并通过 `cx.subscribe` 注册监听器。在这个例子中，
`Counter` 实现了 `EventEmitter<Change>`，并发送一个 `increment` 为 `2` 的
`Change`。GPUI 在更新闭包结束后派发事件，因此执行断言时，订阅者的计数已经
是 `4`。

发送事件不能替代 `cx.notify()`。两者面向不同的监听器：前者是实体的观察者，
后者是事件类型的订阅者。

## 保持订阅有效 {#keep-subscriptions-alive}

只要还需要回调，就保留 `cx.observe` 或 `cx.subscribe` 返回的 `Subscription`。
释放它会注销回调。所有权示例选择了将它分离（detach）。如果希望在订阅的拥有者
被释放时自动注销订阅，请像[测试示例][testing]处理 `_subscription` 那样，
把句柄存储在字段中。

[ownership]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/ownership_post.rs
[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
