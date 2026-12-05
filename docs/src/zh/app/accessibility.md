---
title: 无障碍
description: 让 GPUI 控件可与屏幕阅读器和其他辅助工具配合使用。
---

# 无障碍

在你的应用中提供屏幕阅读器和其他辅助工具可用的控件。为每个控件提供角色、名称，以及工具所需的状态和操作。GPUI 通过 [AccessKit](https://accesskit.dev/) 向操作系统公开这些信息。

这些 API 覆盖程序化无障碍。此外，你还应提供易于阅读的对比度、可调整的文本大小、减弱动态效果和键盘导航。

从仓库根目录运行[无障碍示例](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/a11y.rs)：

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example a11y
```

使用 Tab 和 Shift-Tab 在控件之间移动。借助屏幕阅读器，找到计数器，更改其值，并激活**重置计数器**。

## 描述界面 {#describe-your-interface}

使用无障碍树来描述控件，而不依赖它们的绘制方式。屏幕阅读器可以朗读获得焦点的按钮，语音控制也可以要求同一个按钮执行激活操作。

### 为元素提供稳定的 ID {#give-elements-stable-ids}

通过 `.id("reset")` 之类的调用设置局部 [`ElementId`](https://docs.rs/gpui-pre/latest/gpui/enum.ElementId.html)。GPUI 会将该 ID 与其祖先的 ID 组合成 [`GlobalElementId`](https://docs.rs/gpui-pre/latest/gpui/struct.GlobalElementId.html)。在该示例中，重置按钮和数字调节按钮具有相同的 `"root"` 祖先。没有 ID 的包装器不会参与路径组成。

确保每个全局 ID 在同一帧内唯一，并且对于同一控件在不同帧之间保持稳定。如果你在标签或值发生变化时更改 ID，辅助技术会将其视为移除和添加，而不是更新。在可重新排序的列表中，请使用条目数据中的 ID，而不是它们的位置。

### 设置角色、名称和状态 {#set-roles-names-and-state}

对于表示控件的 `div`，请调用 `.id()` 并通过 `.role()` 设置其角色。仅给 `div` 设置 ID 并不会将其公开到无障碍树中。例如，按钮使用 `Role::Button`，开关使用 `Role::Switch`。

使用 `.aria_label()` 为控件提供无障碍名称。示例中，可见标签为“Reset”的按钮使用“Reset counter”作为无障碍名称。

```rust
{{#include ../../../../crates/gpui/examples/a11y.rs:139:154}}
```

尽可能保持名称稳定，并单独公开变化的状态。例如，开关的名称为“Enable feature”，并通过 `.aria_toggled()` 公开其状态。数字调节按钮使用 `.aria_numeric_value()` 和 `.aria_min_numeric_value()` 公开当前值和下限。

### 为重复文本提供唯一的 ID {#give-repeated-text-unique-ids}

在循环中调用 `text!` 时，请通过 `text!(id = item_id, label)` 传入显式 ID，或者为每个文本元素提供一个具有稳定条目 ID 的父元素。该宏构建的 `Text` 元素，其默认 ID 来自调用位置，而不是文本内容。来自同一调用位置且具有相同祖先 ID 的条目会发生冲突。在示例的固定任务列表中，每个父元素上的 `.id(("task", i))` 使重复的 `text!` 调用彼此区分。

如果父控件已经提供无障碍名称，请使用 `Text::new_inaccessible` 绘制标签，而不向树中添加单独的文本条目。

## 处理辅助技术发起的动作 {#handle-accessible-actions}

辅助技术会向特定元素发送 `AccessibleAction`。这与通过按键绑定分发的 GPUI [`Action`](https://docs.rs/gpui-pre/latest/gpui/trait.Action.html) 不同。

对于同时响应指针点击和无障碍点击的已公开控件，请使用 [`.on_click()`](https://docs.rs/gpui-pre/latest/gpui/trait.StatefulInteractiveElement.html#method.on_click)。对于其他动作，请注册 `.on_a11y_action()` 处理函数。示例中的数字调节按钮注册了 `AccessibleAction::Increment` 和 `AccessibleAction::Decrement`。递增与指针点击一样加一。递减减一，同时确保计数不会低于零。

```rust
{{#include ../../../../crates/gpui/examples/a11y.rs:106:129}}
```

当视图发生变化时，调用 `cx.notify()`，以便下一帧报告新值。

角色不会自动添加键盘行为或管理焦点。请确保交互式控件可通过键盘访问，提供可见的焦点提示，并确保键盘和辅助输入执行的操作与指针输入相同。示例中的控件使用 `.tab_stop(true)`，并在根节点处理 Tab 和 Shift-Tab 来移动焦点。

## 公开合成子节点 {#synthetic-children}

当一个自定义 `Element` 需要公开多个无障碍节点时，请实现 `Element::a11y_synthetic_children`。例如，将文本输入框的文本段公开为子节点，以便辅助工具描述文本及其选区。

在预绘制之后、布局信息可用时添加这些节点。使用 `A11ySubtreeBuilder` 分配稳定的合成 ID、添加子节点，并在其父节点上设置文本选区之类的属性。

## 平台支持 {#platform-support}

GPUI 为 macOS 本机无障碍、Windows UI Automation 和 Linux AT-SPI 提供 AccessKit 适配器。Linux 适配器同时接入 Wayland 和 X11 后端。用户可访问的角色、状态和操作取决于平台和辅助工具。

在你发布的每个桌面平台上进行测试。使用 VoiceOver、Narrator 或 Orca 等屏幕阅读器导航到你的控件。检查阅读器是否朗读其名称和状态、你能否激活它们，以及界面变化时焦点是否仍保持可预测。
