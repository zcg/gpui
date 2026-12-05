---
title: 示例图库
description: 查找涵盖窗口、输入、布局和自定义绘制的 GPUI 示例。
---

# 示例图库

要打开窗口并尝试交互式计数器，请在 GPUI 仓库根目录运行 `hello_world` 和
`testing`。在启动第二个应用前关闭第一个应用。

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example hello_world
cargo run --manifest-path crates/gpui/Cargo.toml --example testing
```

[快速入门](./quick-start.md) 为新桌面应用改编了这些示例。

## 查找框架示例 {#framework-examples}

从下方选择一个示例。在 GPUI crate 目录（`crates/gpui`）中按其名称运行，或打开该
crate 的 `examples/` 目录中的源代码：

```sh
cargo run --example uniform_list
```

### 布局与文本 {#layout-and-text}

- `hello_world`: 为问候文本设置样式，并排列一排彩色方块。
- `grid_layout`: 使用网格布局将元素放在行和列中。
- `text`: 为文本应用样式。
- `text_layout`: 比较文本对齐方式、字重和装饰。
- `text_wrapper`: 查看文本在容器宽度变化时如何换行。
- `uniform_list`: 渲染长列表中的可见行。
- `data_table`: 将虚拟化行、列和自定义滚动条组合在一起。
- `list_example`: 在内容变化时让列表与底部保持对齐。
- `tree`: 渲染深度嵌套的元素树。

### 输入与焦点 {#input-and-focus}

- `input`: 实现文本编辑、选择和剪贴板操作。
- `focus_visible`: 为键盘导航绘制焦点指示器。
- `tab_stop`: 使用 `Tab` 在控件之间移动焦点。
- `drag_drop`: 将项目从拖动源移动到放置目标。
- `mouse_pressure`: 在报告压力的设备上读取压力。
- `scrollable`: 在有界区域内滚动内容。
- `anchor`: 相对于锚点定位一个元素。
- `popover`: 将浮层放置在其他内容上方。
- `a11y`: 向辅助技术公开控件及其动作。
- `testing`: 在窗口测试中测试焦点和动作。
- `view_example`: 在一个窗口中组合文本输入和编辑器视图。
- `active_state_bug`: 隔离按钮的悬停和按下样式。

### 绘制、图像与动画 {#drawing}

- `painting`: 在画布上绘制路径。
- `paths_bench`: 测量路径渲染性能。
- `gradient`: 比较不同色彩空间中的渐变。
- `pattern`: 用重复图案填充背景。
- `opacity`: 调整元素内容透出的程度。
- `shadow`: 比较元素上的盒阴影。
- `image`: 加载本地和远程图像并调整其尺寸。
- `image_gallery`: 在图库中共享缓存图像。
- `image_loading`: 在图像加载期间显示加载状态。
- `gif_viewer`: 显示动态 GIF。
- `svg`: 渲染矢量资源。
- `animation`: 为元素添加动画，并随时间应用变换。
- `svg_animation`: 比较 SVG 动画的实现方式，并观察渲染次数。

### 窗口与应用行为 {#windows}

- `window`: 打开普通窗口、对话框、弹出窗口和悬浮窗口。
- `window_positioning`: 更改窗口打开的位置。
- `window_movable`: 比较带可拖动标题栏和不带可拖动标题栏的窗口。
- `window_shadow`: 自定义窗口阴影。
- `on_window_close_quit`: 窗口关闭时退出应用。
- `move_entity_between_windows`: 在另一个窗口中显示同一个视图。
- `set_menus`: 将应用菜单与动作关联。
- `system_notifications`: 发布、替换和关闭操作系统通知。
- `layer_shell`: 在兼容的 Linux 合成器上打开 layer-shell 表面。
- `toggle_headless`: 连接和断开 Linux 显示器，同时不丢失应用状态。
- `native_view`: 将原生 Web 视图嵌入 macOS 窗口。
- `native_view_appkit_field`: 在 GPUI 与原生 macOS 控件之间移动键盘输入。
- `ownership_post`: 追踪实体如何共享状态。

## 在浏览器中试用示例 {#browser-gallery}

[启动浏览器图库](./platforms/web.md#run-the-gallery)，无需构建桌面应用即可试用其中
精选的示例。选择 **输入** 来编辑和选择文本，或选择 **质数筛选** 来查看后台任务。
