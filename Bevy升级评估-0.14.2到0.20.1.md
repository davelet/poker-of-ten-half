# Bevy 升级评估：0.14.2 → 0.20.1

> 评估对象：`E:\development-programs\rust\poker-of-ten-half`（推十点半）
> 评估日期：2026-12-22　｜　性质：只读分析，未修改任何源码
> 结论一句话：**变动很大（跨 6 个破坏性大版本），但项目够小、耦合够低，值得一次跳到 0.20.1；方式是"UI 层重写 + 逻辑层微调"，不是"重写整个游戏"，更不是逐版本平移。**

---

## 一、先核对一个前提

你记忆里的"快照版本"与仓库实际不符：

| 项目 | 实际情况 | 证据 |
|---|---|---|
| Cargo.toml | `bevy = "0.14.2"`、`rand = "0.8.5"` | `Cargo.toml:7-8` |
| Cargo.lock | `version = "0.14.2"`，`source = registry+https://github.com/rust-lang/crates.io-index` | `Cargo.lock:300-303` |
| 含义 | 这是 **2024-09-06 发布的正式点版本**，不是 git 快照、也不是 RC | crates.io |

唯一带"预览"色彩的是被注释掉的 `bevy_rand = "0.7"`（当年为 0.14 生态准备的第三方随机数插件）。所以下面的对比，是"0.14.2 正式版 → 0.20.1 正式版"，而不是"快照 → 正式版"。

---

## 二、版本跨度（硬指标）

| 指标 | 0.14.2 | 0.20.1 | 变化 |
|---|---|---|---|
| 发布时间 | 2024-09-06 | 2026-10-28 | 跨 **24.9 个月** |
| 中间破坏性版本 | — | 0.15 / 0.16 / 0.17 / 0.18 / 0.19 / 0.20 | **6 个 minor** |
| MSRV（最低 Rust） | 1.79.0 | **1.97.1** | 抬高 18 个小版本 |
| 本机 rustc | — | **1.97.1** | 恰好等于 0.20.1 的 MSRV ✅ |
| crates.io 包体 | 559,480 B | 926,150 B | +65% |
| 依赖图规模（本仓库 Cargo.lock） | 432 个包 | 574 个包（探针 lock 实测） | +33% |
| 官方迁移指南条目（h3 小节计数） | — | 0.15:214 / 0.16:165 / 0.17:117 / 0.18:64 / 0.19:103 / 0.20:75 | **合计 738** |

> 说明：h3 计数含少量章节标题，只能当量级参考，不是"738 条都必须改"。但即使打三折，也是 200+ 条级别的 API 面变更。

---

## 三、六个版本各自"伤"在哪里（只列对本项目有实际杀伤的）

| 版本 | 发布 | 主题 | 对本项目的具体影响 |
|---|---|---|---|
| **0.15** | 2024-11-29 | Required Components 取代 Bundle | `NodeBundle`(24)、`TextBundle`(18)、`ButtonBundle`(6)、`ImageBundle`(2)、`Camera2dBundle`(1) 全部消失；`Style` 并入 `Node`；`TextStyle` 拆成 `TextFont`+`TextColor`；文本 section 改成子实体 `TextSpan` |
| **0.16** | 2025-04-24 | 内建实体关系系统 | `Parent`→`ChildOf`；`despawn()` 默认递归，`despawn_recursive()` 移除（1 处）；`ChildBuilder`→`ChildSpawnerCommands`（12 处）；`Query::single` 返回 `Result` |
| **0.17** | 2025-09-30 | 事件拆分为 Message / Event | `EventWriter`→`MessageWriter`、`send()`→`write()`（4 处）；`StateScoped`→`DespawnOnExit`；`JustifyText`→`Justify`；UI 专用 `UiTransform` 取代 `Transform` |
| **0.18** | 2026-01-13 | 语义收紧 | **同状态 `set()` 也会触发 `OnEnter/OnExit`**（影响本项目"重开 → `set(MatchState::Idle)`"路径）；`RenderTarget` 变组件；`BorderRadius` 并入 `Node` |
| **0.19** | 2026-06-19 | 三大重构：resources-as-components、render-graph-as-systems、Parley 文本 | `Resource` 变成 `Component` 的子 trait，Resource 类型不能再当 Component 用；`TextFont.font` 由 `Handle<Font>` 变 `FontSource`，`font_size` 由 `f32` 变 `FontSize`（**现有 `font_size: 30.0` 直接编译失败**）；`UiWidgetsPlugins`、`InputDispatchPlugin` 并入 `DefaultPlugins` |
| **0.20** | 2026-10-08 | UI 生态再洗牌 | `ui::widgets::Button` 与 `ui::Interaction` **被弃用**，改为 `ui_widgets::Button` + `Hovered`/`Pressed`（本项目 24 处 `Interaction` 轮询、6 处 `ButtonBundle`）；`TextFont::default()` 字号变 `FontSize::Rem(1.)` |

关键信号：**0.20 正在弃用 0.19 刚稳定的按钮 API**。这说明 0.19/0.20 仍处在"架构迁移期"，不是 API 高原。你如果追最新版，要接受"未来 6~12 个月还会有一次 0.21 的破坏"。

---

## 四、本项目的真实改动清单（不是泛泛而谈）

代码规模：**20 个 .rs 文件 / 2,460 行**；最大单文件 `systems/game/mod.rs` 830 行；依赖只有 `bevy` + `rand`，**没有任何第三方 Bevy 插件**。

### A. 编译必改（按出现次数排序）

| # | 现有写法（0.14） | 次数 | 0.20 目标写法 | 主要位置 |
|---|---|---|---|---|
| 1 | `NodeBundle { style: Style{..}, background_color, border_color }` | 24 | `Node { width, height, flex_direction, .. }` + `BackgroundColor(..)` + `BorderColor(..)` | stage.rs(16)、menu.rs(3)、header.rs(2)、splash.rs(1) 等 |
| 2 | `TextStyle`（含 `HanTextStyle` 封装） | 26 | `TextFont { font: FontSource, font_size: FontSize::Px(..) }` + `TextColor(..)` | resources/mod.rs(7)、stage.rs(9)、menu.rs(5)、game/mod.rs(4) 等 |
| 3 | `TextBundle::from_section(text, style)` | 18 | `(Text::new(text), TextFont, TextColor)` | stage.rs(11)、menu.rs(4)、header.rs(3) |
| 4 | `ChildBuilder`（`with_children` 闭包参数） | 12 | `ChildSpawnerCommands`，或改用 `children![..]` 宏 | stage.rs(8)、menu.rs(3)、header.rs(1) |
| 5 | `.sections[0].value = ...` | 12 | `*text = Text::new(..)`；多段才用 `TextSpan` / `TextUiWriter` | game/mod.rs(11)、menu.rs(1) |
| 6 | `Interaction` + `With<Button>` 轮询 | 24 | `Hovered` / `Pressed` 组件（或 `On<Pointer<Click>>` 观察者） | game/mod.rs(14)、menu.rs(8) |
| 7 | `ButtonBundle` | 6 | `(Button(or ui_widgets::Button), Node{..}, BackgroundColor)` | menu.rs(3)、header.rs(2)、stage.rs(1) |
| 8 | `ImageBundle { image: UiImage }` | 2 | `(ImageNode::new(handle), Node{..})` | menu.rs、splash.rs |
| 9 | `EventWriter<AppExit>` / `EventWriter<KeyboardInput>` + `.send()` | 4 | `MessageWriter<..>` + `.write()` | menu.rs(2)、game/mod.rs(1)、… |
| 10 | `Camera2dBundle::default()` | 1 | `Camera2d` | systems/setup.rs:6 |
| 11 | `commands.entity(e).despawn_recursive()` | 1 | `despawn()`（0.16 起默认递归） | systems/mod.rs:15 |
| 12 | `KeyboardInput { .. }` 手工构造 | 4 | 新增 `text`、`repeat` 字段；**更建议整条链路弃用**（见第五节第 4 点） | game/mod.rs |
| 13 | `App::enable_state_scoped_entities::<AppState>()` | 1 | 直接删除，或改用 `DespawnOnExit(AppState::..)` 组件 | main.rs:49 |

### B. 可原样保留（升级的最大缓冲）

| 模块 | 行数 | 说明 |
|---|---|---|
| `rules.rs` 纯函数 + 18 个单测 | 253 | 不碰 Bevy API，零改动 |
| `components/game.rs` | 142 | 纯 `#[derive(Component)]` 数据建模，零改动 |
| 状态机与查询逻辑（`game/mod.rs` 的 deal / next_player / match_ended / setup_match_seats） | ~500 | `init_state`、`OnEnter`、`in_state`、`NextState`、`Query<..>` 基本兼容 |
| `constants.rs` 文案/颜色常量 | 43 | 仅 `BackgroundColor::Srgba` 等构造器保持兼容 |

> 结论：**约 60%~70% 的代码可以留着不动**，改动集中在 `stage.rs(297) + menu.rs(221) + header.rs(66) + splash.rs(54)` 这 584 行 UI 构造，加上零散的 12 处文本写回与 24 处交互。

---

## 五、五个"不是改个名字"的架构级问题

1. **UI 不再有 bundle，"样式对象"这个中间层失去意义。**
   `HanTextStyle(pub TextStyle)` + `get_style()` 的封装在 0.20 无处安放：字体、字号、颜色现在是三个不同组件，且 `font` 类型变成了 `FontSource`。必须把它改造成"组件工厂"，例如 `fn label(text, size, color) -> impl Bundle`。

2. **resources-as-components 让"资源/组件双写"变危险。**
   现在 `FontAssets` + `static mut HAN_FONT_OPTION` 双写同一句柄。0.19 起 `Resource` 就是 `Component`：同一类型的另一份副本插入会**顶掉**别的实体上的副本，且 Resource 会出现在 `Query<&T>` 结果里。升级时应顺便把 `static mut` 全部删掉，只留资源（这也正是 ROADMAP 阶段 4 的计划）。

3. **文本从"字段"变"实体树"。**
   `text.sections[0].value` 是 0.14 的写法；0.20 里 `Text(pub String)`，根文本直接 `*text = Text::new(..)` 即可，但样式不再是文本自身的字段。任何"按 section 下标改字"的代码都要重写；本项目 12 处全部是单段文本，所以改法很轻（不需要 `TextSpan`）。

4. **"按钮点击伪造键盘事件"是升级中最不可预测的一处。**
   当前 `game_button_action` 手工构造 `KeyboardInput` 消息塞进事件队列，依赖内部链路 `Messages<KeyboardInput> → keyboard_input_system → ButtonInput<KeyCode>` 来复用键盘逻辑。0.20 中 `KeyboardInput` 仍是 Message（新增 `text: Option<SmolStr>`、`repeat: bool`），这条链路"可能还能用"，但 0.19 把 `InputDispatchPlugin` 放进了 `DefaultPlugins`，键盘事件还会被派发给焦点实体，行为不再由你独占。**建议彻底废弃该捷径**，改成统一的 `GameCommand`（枚举 / Message），按钮和键盘都只是命令的产生者。

5. **同状态切换语义变化（0.18）。**
   `game_state.set(MatchState::Idle)` 重开时，如果当前已在 `Idle`，0.18 起也会跑一遍 `OnEnter(Idle)` → `match_cleanup + update_stage`，造成重复清盘/重建。需改用 `NextState::set_if_neq()`，或改成显式的 `RestartMatch` 命令。

---

## 六、方案对比：留 / 半程 / 直达

| 维度 | A. 留在 0.14.2 | B. 落到 0.18.1 | C. 直达 0.20.1（推荐） |
|---|---|---|---|
| 编译可用性 | 今天已验证可编（GNU 工具链产物存在） | 需重新验证 | **已实测可编**（见第七节） |
| UI 层改动 | 0 行 | 全部重写（0.15 起 bundle 已消失） | 全部重写（同 B） |
| 额外返工 | 无，但技术债继续累积 | 0.18→0.20 还需再来一次（含按钮 API 完全重做） | 一次到位 |
| 二次风险 | 低 | 中（0.19 三大重构仍要跨） | 中高（0.19/0.20 仍在磨合，0.21 还会破） |
| 长期寿命 | 已落后 2 年，示例/文档逐步失配 | 落后 2 个 minor | 与主线同步 |
| 与 ROADMAP 配合 | 阶段 2.4 结算 UI、2.7 人数标题都要在旧 API 上做，升级后重做一遍 | 同左 | 先升级再写结算 UI，只写一次 |

**推荐 C（0.20.1），退路 B（0.18.1）**：如果 0.20.1 在 GNU 工具链的窗口/渲染上出现硬阻塞，就把同一份"无 bundle"的新 UI 代码退回到 0.18.1（差异主要是按钮 API 与 `TextFont` 的 `FontSource/FontSize`，约 +1 天）。

**明确不推荐**：0.14→0.15→0.16→…→0.20 的逐版本平移。UI 文件会被改 6 遍，其中 0.19→0.20 还要把刚改好的按钮交互再推翻一次，总工时反而更高。

---

## 七、可行性已验证（本次实测，不是推测）

| 验证项 | 命令 | 结果 |
|---|---|---|
| 本机 rustc | `rustc --version` | 1.97.1（2026-07-14），**正好满足 0.20.1 的 MSRV 1.97.1** |
| 0.20.1 依赖解析 + 类型检查 | `cargo +stable-x86_64-pc-windows-gnu check`（空壳工程，DefaultPlugins） | ✅ 通过，冷启动 **11 分 45 秒**，574 个包 |
| 0.20.1 链接成 exe | `cargo +stable-x86_64-pc-windows-gnu build` | ✅ 通过，**15 分 53 秒**，产出 `bevy20probe.exe`（debug 2.03 GB） |
| 旧版 0.14.2 现状 | 仓库 `target/debug/poker-of-ten-half.exe` | 存在可执行产物（939 MB，今日构建），旧版在 GNU 工具链上仍可编 |

> 提醒：Bevy 的 debug 产物本来就大（本项目 0.14.2 的 exe 已 939 MB，0.20.1 达 2.03 GB）。升级后建议在 `Cargo.toml` 加 `[profile.dev] opt-level = 1`、`[profile.dev.package."*"] opt-level = 3`，否则链接与磁盘占用会拖慢迭代。

工具链注意：本机 **MSVC 不可用**（缺 VS C++ Build Tools，且 PortableGit 的 `link.exe` 遮蔽），必须走 `stable-x86_64-pc-windows-gnu`（`run-debug.bat` 已固化）。用默认 MSVC 工具链跑 `cargo check` 会直接报 `linker link.exe not found`，这不是版本问题，是环境问题。

---

## 八、推荐实施路径（不动代码，只给步骤与验收）

| 阶段 | 内容 | 产出 | 预估 |
|---|---|---|---|
| P0 探针 | 独立空壳工程验证 0.20.1 能编、能链接、能开窗 | 结论（已完成 check） | 0.5 h |
| P1 骨架 | 换 `bevy = "0.20.1"`；删 `static mut`；`Camera2d`；`despawn_screen` 改 `despawn`；去掉 `enable_state_scoped_entities` | 能编译、能进 Splash/Menu 空壳 | 0.5 d |
| P2 文本/样式工厂 | 新建 `ui_theme.rs`：`FontSource` + `FontSize::Px` + `TextColor` 的 `label()/title()` 工厂；替换 26 处 `TextStyle`、18 处 `TextBundle`、12 处 `sections[]` 写回 | 文本能显示、能刷新 | 1 d |
| P3 布局重写 | `stage.rs` / `menu.rs` / `header.rs` / `splash.rs`：`Node` + `BackgroundColor` + `ImageNode` + `children!`/`ChildSpawnerCommands` | 界面结构与 0.14 版逐像素对齐 | 1.5~2 d |
| P4 交互统一 | 按钮改 `ui_widgets::Button` 或 `Hovered`/`Pressed`；新增 `GameCommand` 命令，键盘/按钮共用，删除伪造 `KeyboardInput` | 键位 C/Q/P/N/J/R/B 全通 | 0.5~1 d |
| P5 测试与验收 | 修 ECS 测试（Text 组件断言、despawn 语义、InputPlugin）；跑 31 个 `#[test]`（18 个纯函数不动） | 全绿 + 人工验收清单 | 0.5~1 d |

合计：**3.5~5 个工作日**（有 0.19/0.20 经验）；首次接触新 API 约 **6~8 天**。逐版本迁移方案按同样口径约 5~8 天且终点仍要做按钮重写，不划算。

### 验收清单

- [ ] `cargo +stable-x86_64-pc-windows-gnu test` 全绿（31 个测试）
- [ ] 1/2/3 个对手都能完整打完一局，不卡死
- [ ] 键位与按钮一一对应（C 开始 / Q 退出 / P 人数 / N 要牌 / J 停牌 / R 重开 / B 返回）
- [ ] 重开不残留：牌堆/手牌/废牌堆/结算文本全部复位
- [ ] 牌堆计数由 `PokerCardStatus` 统计得出，不从 UI 文本反读
- [ ] 窗口缩放（1280×720 / 1920×1080）下布局不溢出
- [ ] 0.20 的 `FontSource` 正确加载 `Alibaba-PuHuiTi-Regular.otf`，中文不缺字
- [ ] `cargo build` 冷启动时间记录，评估是否影响迭代节奏

---

## 九、升级时建议顺手修掉的旧账（与 ROADMAP 对齐）

1. `static mut` 三处全局（`HAN_FONT_OPTION` / `APP_ICON_IMAGE` / `PANIC_FLAG`）：0.19 语义下更危险，Edition 2024 下直接是硬错误 → 只留 `FontAssets` / `ImageAssets` / `PanicState`。
2. `update_deck_area` 从 UI 文本 `split_whitespace().last().parse()` 反读计数 → 改为按 `PokerCardStatus` 统计（`update_stage` 已有正确实现，可直接复用）。
3. `exit_screen` 只有 `eprintln!` 的 Panic 空壳 → 至少切到 `AppExit` 或 Panic 界面。
4. `HanTextStyle` 里 `unsafe { static.clone() }` 的字体获取 → 走向 `Res<FontAssets>` 注入。

---

## 十、不做什么

- **不要用 BSN / Feathers（bevy_ui_widgets）重写这个游戏。** BSN 语法到 0.20 才"基本定型"，Feathers 是编辑器取向的重型 UI 套件；本项目只需要"Node + Text + 一张图 + 几个按钮"，用新 API 手写最省事、最少踩坑。
- **不要逐版本迁移**（理由见第六节）。
- **不要把玩法改动混进升级 PR**：先让"同版本同行为"通过，再做 ROADMAP 阶段 2/3 的规则与结算改动。

---

## 参考

- 迁移指南 0.14→0.15：https://bevy.org/learn/migration-guides/0-14-to-0-15/
- 0.15→0.16：https://bevy.org/learn/migration-guides/0-15-to-0-16/
- 0.16→0.17：https://bevy.org/learn/migration-guides/0-16-to-0-17/
- 0.17→0.18：https://bevy.org/learn/migration-guides/0-17-to-0-18/
- 0.18→0.19：https://bevy.org/learn/migration-guides/0-18-to-0-19/
- 0.19→0.20：https://bevy.org/learn/migration-guides/0-19-to-0-20/
- crates.io bevy：https://crates.io/crates/bevy
- 0.20.1 API 文档：https://docs.rs/bevy/0.20.1/bevy/
- Bevy 0.20 发布说明：https://bevy.org/news/bevy-0-20/
