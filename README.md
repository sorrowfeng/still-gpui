# Still · Rust + GPUI 示例应用

> 一个安静、克制、能实际操作的专注工作台。原生桌面应用，用 Rust 编写，由 GPUI 在 GPU 上渲染。

![Still · Today · dark](screenshots/01-today-dark.png)

## 立即运行

```bash
git clone https://github.com/sorrowfeng/still-gpui.git
cd still-gpui
cargo run
```

需要 Rust stable（开发时使用 rustc 1.100.1，通过 rustup 安装）与 Cargo。
首次编译需要下载并编译 GPUI / GPUI Kit 的依赖（约 2–3 分钟）；之后增量构建很快。
本项目在 macOS（Apple Silicon）上开发并截图验证；代码本身是跨平台的，但没有在 Windows / Linux 上验证。

关于名字里的 GPUI：**GPUI** 是 Zed 团队的 GPU 加速 Rust 桌面 UI 框架，**GPUI Kit 1.0.0** 在它之上提供开箱即用的主题、组件和覆盖层。

## 能玩什么

| 页面 | 操作 |
| --- | --- |
| **Today** | 点击 **Begin focus** 开始 25 分钟计时；随之会出现 **Pause / Resume** 和重置按钮。切换 25 / 50 分钟档位，勾选、删除或新增任务。任务进度会跟着变；计时归零后，“今日深度工作”和每周柱状图也会累计这次专注。滚动到下方看每周专注柱状图（悬停有 tooltip）。 |
| **Insights** | 面积图、环形图、五周热力图和进度条。切换浅色 / 深色主题后颜色自动适配。 |
| **Components** | 真实可交互的组件展台：Primary / Secondary / Outline / Ghost 按钮、输入框与实时预览、Switch、Checkbox、RadioGroup、Progress、Pill、Toast 通知、Dialog。 |
| **Settings** | 切换 Light / Dark、25 / 50 分钟、演示开关；底部有 Keyboard shortcuts、Start fresh 和 About。Reset 会弹出确认对话框。 |
| **命令面板** | 任意页面按 **⌘ K**，搜索并运行命令，例如“Go to Insights”“Add a task”“Switch to light mode”。 |

### 快捷键

| 键 | 动作 |
| --- | --- |
| `⌘ K` | 打开命令面板 |
| `⌘ B` | 收起 / 展开侧栏（标题栏左侧也有可见的开关按钮） |
| `⌘ ⇧ T` | 切换浅色 / 深色 |
| `⌘ 1` / `⌘ 2` / `⌘ 3` / `⌘ 4` | Today / Insights / Components / Settings |
| `⌘ ,` | Settings |
| `⌘ N` | 新增任务 |
| `⌘ Q` | 退出 |

### 更多实拍

- [浅色主题的 Today](screenshots/02-today-light.png)
- [专注计时运行中](screenshots/09-focus-running.png)
- [滚动后的每周节奏柱状图](screenshots/03-today-rhythm.png)
- [Insights · 面积图 / 环形图 / 热力图](screenshots/04-insights-dark.png)
- [Components 组件展台](screenshots/05-components-dark.png)
- [Settings](screenshots/07-settings-dark.png)
- [⌘ K 命令面板](screenshots/08-command-palette.png)
- [新增任务对话框](screenshots/10-add-task-dialog.png)

这些图由应用内置的 GPUI Kit driver 驱动真实窗口后离屏截图，均为 2x（2640×1676）：没有换皮、没有浏览器截图，也没有后期拼贴。

## 参考的流行开源项目

| 项目 | 参考了什么 |
| --- | --- |
| [**GPUI** · Zed Industries](https://github.com/zed-industries/gpui) | GPU 加速的 Rust UI 框架；Zed 编辑器的渲染、布局、焦点、动作和实体状态模型都建立在它上面。 |
| [**GPUI Kit** · Longbridge](https://github.com/longbridge/gpui-kit) | 一个依赖 `gpui-kit` = GPUI + `gpui-base` + `gpui-component` + Lucide 图标，开箱即用的主题、60+ 组件、Chart、Command、Dialog、Sidebar、Root 覆盖层。它来自 Longbridge Pro 桌面端的生产实践。参见 [gpui.rs](https://gpui.rs/) 和 [GPUI Kit 官网](https://gpui-kit.com/)。 |
| [**shadcn/ui**](https://ui.shadcn.com/) | 主题 token、受控组件约定（owner 保存值、回调只报告意图、然后 notify）和“默认好看、按需拆改”的组合方式。 |
| [**Linear**](https://linear.app/) · [**Raycast**](https://www.raycast.com/) · [**Zed**](https://zed.dev/) | 界面结构参考：克制的深色中性表面 + 一个强调色、常驻侧栏、命令面板、键盘优先、少量而明确的层级。 |
| [**Flexoki**](https://github.com/kepano/flexoki) | 配色灵感：暖纸色与墨色、青绿色主色和低饱和图表颜色。 `themes/still.json` 是在这个方向上为本项目写的 Still 主题，不是直接复制的产品主题。 |
| [**Lucide**](https://lucide.dev/) | 图标（由 GPUI Kit 的默认图标资产提供）。 |

## 项目结构

```text
still-gpui/
├── Cargo.toml / Cargo.lock       # 只直接依赖 gpui-kit = "=1.0.0"
├── rust-toolchain.toml            # stable + rustfmt
├── themes/still.json              # Still Light / Still Dark 语义 token
├── src/
│   ├── main.rs                    # 应用启动、窗口选项、全局快捷键绑定
│   ├── app.rs                     # StillApp 状态、动作、计时器、命令面板、对话框
│   ├── theme.rs                   # 加载并启用随项目分发的主题
│   ├── ui.rs                      # card / pill / icon bubble / page header / duration
│   └── views/
│       ├── mod.rs                 # 侧栏与页面模块声明
│       ├── today.rs               # Today：专注环 + 任务 + 统计 + 柱状图
│       ├── insights.rs            # Insights：AreaChart + PieChart + 热力图 + Progress
│       ├── playground.rs          # Components：组件展台
│       └── settings.rs            # Settings + About / Reset 确认
├── screenshots/                   # 实拍截图（由 driver 生成）
└── scripts/
    ├── capture.driver             # 61 条 driver 指令的截图巡检脚本
    └── capture.sh                 # 一键重跑巡检
```

## 实现要点

- **只有一个直接依赖 `gpui-kit`**。`gpui` 通过 `use gpui_kit::*` 使用；应用统一用 `extern crate gpui_kit as gpui`，避免混用旧版 `gpui-component`。
- **默认深色、另有完整浅色主题**：`themes/still.json` 里两套语义 token 共用同一套布局与代码。浅色不是滤镜，所有颜色都由 `cx.theme()` 提供；应用 UI 里没有硬编码十六进制颜色。
- **自定义绘制的 UI 由语义 token 组合**：专注卡片的渐变、圆环、图标气泡、pill、暖色热力图格子，都从当前主题取色。
- **共享状态集中在 `StillApp`**：计时器 `FocusTimer`、任务列表、主题状态、页面和 playground 状态都是普通 Rust 数据。一个后台任务每秒递减计时器；切换页面不会重置它。
- **Root 统一管理覆盖层**：`gpui_kit::open_window` 挂载 Root；`window.open_dialog`、`window.push_notification` 和 `window.close_dialog` 负责焦点、遮罩、层叠与关闭。
- **键盘路径可用**：根视图 `track_focus` + key context，`actions!` 定义动作，`cx.bind_keys` 绑定；打开对话框后焦点被正确转移，`Esc` 关闭后回到原上下文。
- **命令面板复用 `Command` / `CommandState`**：搜索、箭头选择、Enter 运行、Esc 关闭以及 `on_confirm` 索引全部由 GPUI Kit 处理。
- **单元测试** 覆盖计时器格式化/进度和时长格式化：`cargo test` 3/3 通过。`cargo check --features driver` 与 `cargo build --features driver` 零警告。

## 已验证的交互

通过 `GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1320x880 ./target/debug/still-gpui` 在真实窗口里实际驱动验证：

- 主题切换、亮/暗两套布局与组件颜色；
- 专注计时开始 → Pause → Resume → Reset；Reset 后恢复 Begin focus；
- 任务新增（输入文字 + Enter）、完成/删除、任务计数和进度条；
- `⌘ K` 打开命令面板 → 输入 Insights → Enter 跳转；面板内 Add a task → 弹出任务对话框 → 输入 → Enter → 新任务出现；
- Components：按钮状态文本、Input 双向预览、Switch / Checkbox / RadioGroup 状态、Dialog 打开与关闭、Toast 通知；
- Settings：Light / Dark、25 / 50 分钟、底部 About 对话框、重置确认和重置后的默认状态；
- `⌘ 1–4` / `⌘ B` / `⌘ ⇧ T` / `⌘ N` / `⌘ ,` 等快捷键，以及折叠侧栏后的布局；

### 复现截图巡检

```bash
# 需要 macOS（离屏 Metal 截图）、Rust，以及已安装的 GPUI Kit 依赖
./scripts/capture.sh
```

脚本会构建 `driver` feature 的 debug 版本，把 10 张截图写进 `screenshots/`；只要有一条 driver 指令返回 `{"ok":false}` 就会以非零退出码失败。

```bash
cargo test
cargo check --features driver
cargo fmt --check
```

## 说明与边界

- 数据目前只存在内存里：重启后任务、计时器、设置回到初始示例值；这是刻意的演示范围，还没有做本地持久化。
- “Ambient tick” 是设置 UI 演示，不会真正播放声音；“Gentle reminders / Auto-start breaks” 也是设置状态演示，不会后台触发系统通知。
- 计时完成后会回到就绪状态并累计今日完成次数和分钟数。25 分钟是真实时间；想快速验证完成态，可以临时把 `app.rs` 里 `FocusTimer::new(25)` 的时长改短。
- `screenshots/` 中的截图是用本项目的 driver 对最终代码生成的，没有使用设计稿占位图。
- 第三方依赖和资产遵循各自许可证：GPUI / GPUI Kit 为 Apache-2.0，Lucide 图标有单独许可证。本项目自身代码以 [MIT License](LICENSE) 开源。
