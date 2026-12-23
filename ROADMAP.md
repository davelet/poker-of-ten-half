# 推十点半 — 优化与完善工作路径

> 维护日期：2026-12-22  
> 仓库：`E:\development-programs\rust\poker-of-ten-half`  
> 分支：`bevy-0.20`（升级分支），基线提交 `7d34cee`（`develop`）  
> 说明：本文件是持续更新的进度看板。`[x]` 表示已完成并验收，`[ ]` 表示待开始/进行中。每次推进后请同步更新「五、进度记录」。

---

## 一、当前基线

- 已克隆仓库到 `E:\development-programs\rust\poker-of-ten-half`，工作区除新增脚本外干净。
- 已确认本机 MSVC 工具链不可用：缺 VS C++ 构建工具，且 PortableGit 自带的 `usr/bin/link.exe`（coreutils 的 `link`）遮蔽了 MSVC 的 `link.exe`，链接时报 `link: extra operand ...`。改用已安装的 GNU 工具链可成功编译运行。
  - 复核补充：GNU 工具链自带 `rust-lld` 与 self-contained 运行时，**不依赖 MSYS2/MinGW**。实测在纯 Windows PATH 下即可完成链接，产物只依赖 Windows 系统 DLL。因此 `run-debug.bat` 不再注入 `D:\Program Files\msys64\mingw64\bin`。
- 已新增 `run-debug.bat`（根目录，双击以 debug/dev profile 启动），**未提交**。
- 已完成静态读码审查，识别出的核心问题：10 点计分错误、爆点阈值错误、胜负判定完全缺失、`SkipTurn` 永不清空、对手数选择不生效、重开状态不重置、Panic 处理空壳、0 测试。
- 二次复核（逐条对照源码 + 一次真实 `cargo check`）确认上述判断全部属实，并补充识别出 5 处此前遗漏的缺陷，已并入「二、需求功能点对照」第 16~19 行与阶段 1/3/4 的对应条目。
- **阶段 1 已落地源码修改**：手牌归属建模（`PokerCardStatus::OnHand(MatchState)`）、点数模型改由牌面数据直接计算、爆点阈值 `> 10.5`、卡槽按序号显式定位、抽出 `src/rules.rs` 纯函数模块并新增 15 项测试（10 项纯函数 + 5 项 ECS 回归）。`cargo test` 全绿，`cargo build` warning 由 11 条降到 5 条。
- 同时顺带修掉阶段 3 的 3.1/3.4/3.5 与阶段 2 的 2.5/2.6（详见各阶段勾选项）——它们是阶段 1 改动的前置依赖：点数改读牌面数据后，重开时若不重置牌状态，点数会算错。
- 尚未做交互式玩法验证（按要求未再次启动游戏），阶段 1.6 仍待人工确认。

---

## 二、需求功能点对照

| # | 功能点 | 来源 | 当前实现 | 状态 | 纳入阶段 |
|---|--------|------|----------|------|----------|
| 1 | A~9 = 1~9 点；10/JQK/王 = 0.5 点 | README | 已修复：`point_of_rank` 按 README 映射（`components/game.rs`），点数由 `rules::hand_point` 直接从牌面数据累计，不再从 UI 文本反推 | 已修复 | 阶段 1 ✅ |
| 2 | 最多 5 张牌 | README | 已修复：按真实手牌数 `rules::is_full` 判定，不再依赖文本槽数量 | 已修复 | 阶段 1 ✅ |
| 3 | 未超 10.5 且不足 5 张可主动停牌 | README | J 键 / 停牌按钮 | 已实现 | 验收 |
| 4 | 超过 10.5 点爆点 | README | 已修复：统一走 `rules::is_bust`（`> 10.5`，正好 10.5 不爆） | 已修复 | 阶段 1 ✅ |
| 5 | 比较点数/牌数判定胜负 | README | 已修复：新增 `rules::seat_beats` / `rules::judge_match` 纯函数。裁决顺序为「爆点优先 → 点数大者赢 → 点数相同牌多者赢 → 点数牌数都相同庄家赢 → 都非庄家则先到者赢」；`match_ended` 负责结算并写入 `MatchOutcome`，结果文本显示在桌面上 | 已修复 | 阶段 2 ✅ |
| 6 | 平局（点数牌数都相同）庄家胜；都爆点庄家胜 | README | 已修复：庄家固定为南家（`rules::DEALER_SEAT`），顶部标题与南家名字都标出「你是庄家，平局算你赢」；多对手时庄家需赢过每一个闲家 | 已修复 | 阶段 2 ✅ |
| 7 | 每轮弃牌入废牌堆，继续用剩余牌 | README | 已明确：牌进 Used 后不回收；牌堆耗尽用现有手牌补记成绩并结束本局，按 R 才重新洗整副（见 3.2） | 已实现 | 阶段 3 ✅ |
| 8 | 1/2/3 个对手可选 | 菜单 UI | 已修复：座位标记改由 `setup_match_seats` 在进入对局时按当前 `MatchPlayerCount` 重建，不再依赖 Startup | 已修复 | 阶段 2 ✅ |
| 9 | 键盘与按钮操作（C/Q/P/N/J/R/B） | 菜单/游戏 UI | 已实现 | 已实现 | 验收 |
| 10 | 字体与图标资源加载 | `assets/` | 资源写入 `FontAssets`/`ImageAssets` 但 UI 仍用 unsafe static | 部分实现 | 阶段 4 |
| 11 | debug 模式一键启动 | 本次需求 | `run-debug.bat` | 已实现 | 阶段 0 |
| 12 | 豆子/计分结算 | 代码有 `MatchCoin` 与 "豆子100" 文本 | 已实现：`SeatBeans` 资源 + `rules::bean_deltas` 逐对结算（庄家 vs 每个闲家各一注 10 豆），按 R 跨轮累计、新局重置 100；面板实时显示，结算文本标注变动；空壳 `MatchCoin` 已删除 | 已实现 | 阶段 2 ✅ |
| 13 | Splash / Menu / Game / Panic 状态机 | 代码 | Panic 状态只有空 `exit_screen` | 部分实现 | 阶段 4 |
| 14 | WASM 运行 | README | 文档称 trunk + wasm-bindgen 方案失败；复核确认**当前不可运行**：`Cargo.toml` 未直接依赖 wasm-bindgen（仅作 bevy 的传递依赖）、源码无 `greet` 导出、`index.html` 引用的 `poker-of-ten-half.js` 与 `greet()` 均不存在。注：`wasm32-unknown-unknown` target 在 GNU 工具链上**已安装**，缺的是依赖与产物 | 不可运行 | 阶段 5 |
| 15 | 自动化测试 | 仓库现状 | 已有 47 项：`src/rules.rs` 24 项纯函数边界测试、`systems/game/mod.rs` 11 项 ECS 回归、`systems/game/play_tests.rs` 12 项完整对局集成测试；`cargo clippy --all-targets -- -D warnings` 0 告警 | 已实现 | 阶段 1 ✅ / 阶段 4 ✅ |
| 16 | 手牌归属建模（胜负判定的前置） | 实现前提 | 已实现：`PokerCardStatus::OnHand(MatchState)` 携带持有者，点数按玩家累计 | 已修复 | 阶段 1 ✅ |
| 17 | 槽位遍历顺序稳定 | 隐含要求 | 已修复：改用 `rules::slot_index_for` 按序号显式定位卡槽，牌面与点数写入同一序号，不依赖查询迭代顺序 | 已修复 | 阶段 1 ✅ |
| 18 | 弃牌堆计数与状态一致 | README | 已修复：`update_stage` 改为统计 `Used` 并按基准文案幂等重写；`match_ended` 移除提前 `break` | 已修复 | 阶段 3 ✅ |
| 19 | 非数字槽位文本不 panic | 健壮性 | 已修复：点数不再从文本解析，`parse::<f32>().ok().unwrap()` 已删除 | 已修复 | 阶段 1 ✅ |
| 20 | 启动即判负（`next_player` 误触发） | 集成测试发现 | 已修复：`DealPokerInMatch` 的初始状态 `End` 会触发一次 `OnEnter(End)` → `next_player`，此时 `MatchState` 还是 `SouthTurn`，落进 `_ => Ended` 分支 → 游戏开局就结束、控制台打印 `MATCH ENDED` | 已修复 | 阶段 1 ✅ |
| 21 | 任何时候按 N 都能抢牌 | 规则审计发现 | 已修复：`game_key_input` 增加回合守卫——只有 `MatchState::SouthTurn`、本人未停牌、且已进入对局画面时才响应 N/J。审计实测原先可攒到 27 张 | 已修复 | 阶段 2 ✅ |
| 22 | 5 张上限可被绕过 | 规则审计发现 | 已修复：`deal_single_poker` 增加 `is_full` 硬校验；牌面槽位 `slot_index_for` 仍按序号写入，超限时不再写入越界槽 | 已修复 | 阶段 2 ✅ |
| 23 | 其他三家停牌后整局提前判负 | 规则审计发现 | 已修复：`next_player` 重写为「按 南→东→北→西 找下一个未停牌座位」，不再因「其他人都停了」就判负——玩家手里还有牌时仍可继续要牌 | 已修复 | 阶段 2 ✅ |
| 24 | 停牌顺序（先到先得） | 新规则要求 | 已修复：新增 `StopOrderCounter` 与 `PlayerFinish`，停牌时分配递增序号，用于裁决「点数相同且都不是庄家时率先到达者赢」 | 已修复 | 阶段 2 ✅ |
| 25 | 至少要 1 张牌才能停牌 | 新规则要求 | 已修复：0 张牌时按 J 不生效，否则 0 点会直接赢 | 已修复 | 阶段 2 ✅ |

---

## 三、分阶段工作路径

### 阶段 0 — 基线与环境（已完成）

- [x] 克隆仓库到约定目录，确认 `develop` 分支与提交
- [x] 定位并绕开本机 MSVC/GNU 链接器冲突
- [x] 验证可编译、可启动、窗口与渲染器正常
- [x] 新增 `run-debug.bat` 一键启动脚本
- [x] 完成静态审查，产出问题清单

**验收**：能复现编译与启动；脚本可被双击使用；问题清单已记录。

### 阶段 1 — 规则正确性（P0，代码已完成，待交互验收）

- [x] 1.1 **建模手牌归属**：`PokerCardStatus::OnHand(MatchState)` 携带持有者，`deal_single_poker` 落牌时写入归属玩家，点数按玩家累计
- [x] 1.2 统一点数模型：新增 `components::game::point_of_rank`（A~9 自然点、10/JQK/王半点），`display_pokers` 改用 `rules::hand_point` 直接累计牌面点数，删除 `f>10 || f<1 => 0.5` 的兜底算法与 UI 文本反推
- [x] 1.3 修正爆点判定：统一走 `rules::is_bust`（`> 10.5`），正好 10.5 不再被误判爆点
- [x] 1.4 消除槽位遍历的顺序依赖：改用 `rules::slot_index_for` 按卡槽序号显式定位，牌面与点数写入同一序号；`parse::<f32>().ok().unwrap()` 的 panic 风险一并消除
- [x] 1.5 抽出纯函数并补单元测试：新增 `src/rules.rs`（`MAX_HAND_CARDS`/`BUST_POINT`/`BOT_STOP_POINT`/`hand_point`/`sum_points`/`is_bust`/`is_full`/`slot_index_for`）+ 10 项纯函数边界测试；另在 `systems/game/mod.rs` 补 5 项 ECS 回归测试
- [x] 1.5b 补 headless 集成测试：新增 `systems/game/play_tests.rs`，用 `MinimalPlugins` + `StatesPlugin` + `InputPlugin` 驱动真实 `game_plugin` 全套系统，跑完整对局并校验「能打完、不卡死、牌数守恒、5 张上限、重开清盘」。**这一层测出了 1.6 之外的真实缺陷**（见第 20 行：启动即判负）
- [ ] 1.6 交互验证：手动发到 10、J/Q/K、王、10.5，确认显示与爆点行为符合 README（**待做，需手动启动游戏**）

**验收**：所有牌点数符合 README；10.5 不爆、11 爆；5 张上限在任意槽位顺序下都成立；`cargo test` 通过且覆盖上述边界。
**当前状态**：代码侧验收已通过（19/19 测试绿，`cargo build` 通过），仅剩 1.6 的人工交互确认。

### 阶段 2 — 回合与胜负闭环（P0，核心）

- [x] 2.1 修复 `SkipTurn` 生命周期：座位标记与「本轮停牌」分离；`setup_match_seats` / `match_cleanup` 按对手数重建座位标记并清掉上一轮记录
  - 已完成。座位标记由 `setup_match_seats` 按对手数生成，「本轮停牌」复用 `SkipTurn`，重开时（`match_cleanup`）一并清掉并重建
- [x] 2.2 实现胜负判定：`rules::seat_beats` + `rules::judge_match` 纯函数，爆点优先 → 点数大者赢 → 点数相同牌多者赢 → 点数牌数都相同庄家赢 → 都非庄家则先到者赢；`match_ended` 结算并写入 `MatchOutcome`
- [x] 2.3 明确「庄家」是谁：固定为南家（玩家自己），README 与代码注释已写明；界面顶部与南家名字都标出庄家身份
- [x] 2.4 胜负结果 UI 与豆子结算：`rules::bean_deltas` 逐对结算（庄家与每个闲家各赌一注 10 豆，`INITIAL_BEANS = 100`），`SeatBeans` 资源跨轮累计、`setup_match_seats` 新局重置；面板豆子文本挂 `PlayerCoinShown` 由 `show_seat_beans` 刷新；结算文本附各家「豆±10」变动；删除空壳 `MatchCoin`
- [x] 2.5 修复对手数选择：座位标记改由 `setup_match_seats` 在 `OnEnter(AppState::Game)` 与重开时按当前 `MatchPlayerCount` 重建，不再依赖 Startup 生成的 `SkipTurn`
- [x] 2.6 修正 `waiting_deal_south` 检查 `SouthTurn` 但实际 spawn `DealingSouth` 的不一致
- [x] 2.7 去掉 `header.rs` 硬编码「双人对局」，改为「N个对手 · 你是庄家，平局算你赢」
- [x] 2.8 回合守卫：N/J 只在自己回合且未停牌时生效，杜绝抢牌；`deal_single_poker` 增加 5 张硬校验；`next_player` 重写轮转逻辑，修掉「其他三家停牌就整局判负」

**验收**：连续多轮不会全员永久出局；1/2/3 对手均可完整对局；每轮显示胜负；平局按庄家胜；无卡死轮次。

### 阶段 3 — 轮次与重开一致性（P1）

- [x] 3.1 `match_cleanup` 重置 `PokerCardStatus`、牌堆/废牌堆计数和 UI 文本；按 R 后可从干净状态再来一局
  - 说明：`DeckTable` 这个 Resource 在代码里从未被读写，本次未动它
- [x] 3.2 定义牌堆耗尽规则：本轮不把 Used 洗回，耗尽时用现有手牌补记成绩并结束本局，按 R 重开才重新洗整副（与 README「按 R 重新开始（整副牌重新洗过）」一致）；新增 `deck_exhaustion_ends_round_without_reshuffling_until_restart` 测试钉死该行为
- [x] 3.3 验证从游戏返回菜单再进入、以及多轮连续游戏后状态一致：`reentering_game_from_menu_starts_a_fresh_playable_round`、`beans_accumulate_across_rounds_and_reset_on_new_game`、`restarting_with_r_clears_the_table` 三项集成测试覆盖
- [x] 3.4 修复 `update_stage` 与 `update_deck_area` 两套计数逻辑的重复/不一致
  - `update_stage` 改为按 `DeckArea` 组件分别统计 `OnTable`/`Used` 并按基准文案幂等重写（不再依赖查询顺序拼字符串），重开时可直接重复调用
- [x] 3.5 修复 `match_ended` 的提前 `break`：移除对 `OnTable` 的 `break`，改为遍历全部牌把 `OnHand` 一律转成 `Used`

**验收**：按 R、返回菜单、连续多轮后牌数不丢失不重复，UI 计数与实际牌状态一致。

### 阶段 4 — 稳定性与代码质量（P1）

- [x] 4.1 完成资源安全重构：UI 改为读取 `FontAssets`/`ImageAssets`，移除 `HAN_FONT_OPTION`/`APP_ICON_IMAGE` 等 unsafe static，消除 `static_mut_refs` warning（Bevy 0.20 升级时一并改为 `OnceLock`，`static mut` 已清零）
  - 现状是**双写**而非「未迁移」：`splash.rs:15,21` 每次启动同时写入新 Resource 与旧 static，`resources/mod.rs:96,123` 仍读旧的 static。应删掉 static 写入侧，UI 只读 Resource
- [x] 4.2 清理空脚手架：删除空壳资源 `MatchPokerSuitCount`、`DeckTable`、`PanicState` 与未用常量 `STAGE_PADDING`，移除 crate 级 `#![allow(dead_code)]`，纯测试函数标 `#[cfg(test)]`；修复 `display_pokers` 的 `never_loop` 报错；`cargo clippy --all-targets -- -D warnings` 0 告警
- [ ] 4.3 把 `exit_screen` 做成可见错误页或安全退出，避免 panic 后窗口空转（现状：`PANIC_FLAG` 在 panic hook 置位，但 Bevy 默认 system panic 会终止主循环，`OnEnter(AppState::Panic)` 实际不可达）
- [x] 4.4 CI 增加 `cargo clippy --all-targets -- -D warnings`（`.github/workflows/rust.yml` 在 `ubuntu-latest` 上跑 build / test / clippy）
  - 说明：Bevy 系统参数个数与 Query 元组复杂度在 `src/main.rs` 统一 `#[allow(clippy::too_many_arguments, clippy::type_complexity)]`，避免掩盖其他告警
- [x] 4.5 补充 README：本地运行说明（含 GNU 工具链/`run-debug.bat`）、规则细节、庄家定义、操作表与技术栈（Bevy 0.20.1 / Rust 1.97.1）
  - GNU 工具链自包含（内置 `rust-lld`），无需 MSYS2/MinGW，README 不应再暗示需要装 MinGW

**验收**：`cargo build` 0 warning；`cargo test` 通过；panic 有用户可见反馈；文档与实现一致。

### 阶段 5 — 体验增强（P2，可选）

- [ ] 5.1 机器人策略可配置（当前 `point > 8` 停牌写死）
- [x] 5.2 用真实牌面图片替换文字花色/点数显示（见 5.6 / 界面方案 P2：55 张程序化 PNG + 卡背 + 毡面暗纹，缺资产回退文字牌面）
- [x] 5.3 加入发牌/弃牌动画与简单音效（见 5.6 / 界面方案 P2：自写 UI 插值动画 + 3 个合成 WAV + 音量开关）
- [x] 5.4 完善豆子下注与多局累计计分（阶段 2.4 已落地：初始 100 豆、每注 10 豆逐对结算、跨轮累计、新局重置）
- [x] 5.5 WASM 构建：已复核为当前不可运行（`Cargo.toml` 未直接依赖 wasm-bindgen、源码无 `greet` 导出、`index.html` 引用的产物不存在；`wasm32-unknown-unknown` target 已装）。按二选一方案在 README 明确写「暂不支持 WASM」并删除误导性的构建命令

**验收**：按优先级取舍，不阻塞阶段 1~4 的交付。

### 阶段 6 — 框架升级（Bevy 0.14.2 → 0.20.1，已完成）

- [x] 6.1 版本评估：确认旧版本是 0.14.2（2024-09-06 正式版，非 git 快照），最新为 0.20.1（2026-10-28），跨 6 个破坏性 minor；官方迁移指南 h3 小节合计 738 条，MSRV 1.79 → 1.97.1，依赖图 432 → 574 包
- [x] 6.2 决策：一次直达 0.20.1，只重写 UI/输入层（约 700~900 行），规则层不动；不逐版本平移，不引入 BSN/Feathers
- [x] 6.3 依赖升级：`bevy = { version = "0.20.1", features = ["complex_script_segmentation"] }`；修掉 `gpu-allocator 0.28 → gilrs-core → windows 0.58` 与 `wgpu-hal 30 → windows 0.62` 的版本冲突（`cargo update -p gilrs-core`）
- [x] 6.4 UI 层迁移：`NodeBundle → Node`、`TextBundle/TextStyle → TextFont+TextColor`、`ImageBundle → ImageNode`、`Camera2dBundle → Camera2d`、`despawn_recursive → despawn`、`Val::Percent/Px → percent()/px()`、`BorderColor::all`
- [x] 6.5 资源与全局量：`static mut HAN_FONT_OPTION/APP_ICON_IMAGE/PANIC_FLAG` → `OnceLock`（`HAN_FONT/ICON_IMAGE/PANIC_FLAG`）
- [x] 6.6 输入层重构：删除伪造 `KeyboardInput` 的 `game_button_action`，改为 `GameCommand` 消息 + `game_button_clicks`（`Button` + `Added<Pressed>`）+ `handle_game_command` 单一处理点；键盘也走同一命令通道；新增 `ButtonColors` 与统一 `update_button_colors`
- [x] 6.7 状态机语义恢复：0.18 起同值 `set` 也会触发 `OnEnter/OnExit`，`set_if_neq` 在 0.20 改名 `set_if_different`，20 处 `game_state/deal_state.set` 全部替换，避免 Ended/SouthTurn 反复重入
- [x] 6.8 测试与验证：`cargo test` 35/35 通过（`Text::from_section → Text::new` 等 5 处断言适配），`cargo check --all-targets` 0 warning；真实窗口冒烟：菜单/对局渲染、中文、hover 变绿、对手数 +1、C/N/J 行为、结算文案与牌堆计数均正常
- [x] 6.9 UI 排版修正：菜单 1280×720 溢出（标题 80→64、图 350→240、按钮 220），对局底部按钮换行（28/40/32 分栏 + 按钮占满列宽），牌堆断行（字号 60/30 → 48/26）

**验收**：升级后规则与玩法不变，`cargo test` 全绿，真实窗口可完整打完一局并结算。
---

## 四、依赖关系与建议顺序

```
阶段 0（已完成）
   ↓
阶段 1 规则正确性  ← 先修计分，否则胜负判定没有意义
   │  1.1 手牌归属建模是本阶段的地基，后续步骤都依赖它
   ↓
阶段 2 回合与胜负闭环  ← 游戏真正「成为游戏」的关键
   ↓
阶段 3 轮次与重开一致性
   ↓
阶段 4 稳定性与代码质量
   ↓
阶段 5 体验增强
```

阶段 1 和阶段 2 是必须完成的核心路径；阶段 4 可与阶段 3 部分并行，但建议放在功能闭环之后，避免边改边重构。

---

## 五、进度记录

| 日期 | 进展 | 产物 | 备注 |
|------|------|------|------|
| 2026-12-22 | 克隆仓库、确认分支与提交 | `E:\development-programs\rust\poker-of-ten-half` | `develop` @ `252a0f0` |
| 2026-12-22 | 解决工具链冲突并验证启动 | GNU 工具链编译成功 | 默认 MSVC 不可用；生成 debug exe 约 895 MB |
| 2026-12-22 | 新增 Windows 一键启动脚本 | `run-debug.bat` | 未提交到 git |
| 2026-12-22 | 完成静态审查，列出功能缺口 | 本文件「二、需求功能点对照」与阶段 1~4 | 未修改游戏源码 |
| 2026-12-22 | 制定工作路径与进度表 | `ROADMAP.md` | 当前处于阶段 0 完成、阶段 1 待开始 |
| 2026-12-22 | 复核 ROADMAP 结论与源码一致性 | 逐条对照源码 + 一次真实 `cargo check` | 核心判断全部属实；补充 5 处遗漏缺陷，修正 4 处措辞不准 |
| 2026-12-22 | 确认 GNU 工具链无需 MSYS2 | `run-debug.bat` | 自带 `rust-lld`，纯 Windows PATH 即可链接，产物只依赖系统 DLL；已移除 MSYS2 注入 |
| 2026-12-22 | 修复 `run-debug.bat` 三处问题 | `run-debug.bat` | CARGO_HOME 兜底路径修正、工具链检测改用目录检查、成功后保留输出；未提交 |
| 2026-12-22 | 落地阶段 1（规则正确性）源码改动 | `src/rules.rs`（新增）、`src/components/game.rs`、`src/systems/game/mod.rs`、`src/systems/setup.rs`、`src/plugins/mod.rs`、`src/main.rs` | 手牌归属建模、点数改读牌面数据、爆点阈值 `> 10.5`、卡槽按序号定位 |
| 2026-12-22 | 补 15 项自动化测试 | `src/rules.rs` 10 项 + `src/systems/game/mod.rs` 5 项 ECS 回归 | `cargo test` 15/15 通过；CI 既有 `cargo test --verbose` 步骤现在有测试可跑 |
| 2026-12-22 | 顺带修掉阶段 3.1/3.4/3.5 与阶段 2.5/2.6 | 同上 | 重开一致性、弃牌计数、座位标记重建；`cargo build` warning 11 → 5 |
| 2026-12-22 | 补 headless 集成测试 | `src/systems/game/play_tests.rs` | 驱动真实对局；测出「启动即判负」缺陷（`next_player` 被 `DealPokerInMatch` 初始状态 `End` 误触发） |
| 2026-12-22 | 修 `next_player` 误触发 | `src/systems/game/mod.rs` | `SouthTurn`/`Idle` 显式分支，不再落到 `_ => Ended`；开局不再直接判负 |
| 2026-12-22 | 测试累计 19 项 | `src/rules.rs` 10 + `systems/game/mod.rs` 5 + `play_tests.rs` 4 | `cargo test` 19/19 通过 |
| 2026-12-22 | 规则评审：审计出 6 处实现缺陷 | 临时 headless 测试（已删除） | 实测：停牌后仍能偷牌、5 张上限被绕过（可攒 27 张）、牌堆耗尽无胜负、废牌堆被 R 键整副复位、爆点无提示、机器人阈值写死 |
| 2026-12-22 | 规则补齐（用户确认） | README | 庄家固定南家（玩家自己）；不超过十点半时点数大者赢；点数相同牌多者赢；点数牌数都相同庄家赢；都非庄家则先到者赢。用户先误说成「点数小者赢」，随后更正为「点数大者赢、同点牌多者赢」 |
| 2026-12-22 | 落地阶段 2（胜负闭环 + 回合守卫） | `src/rules.rs`、`src/components/game.rs`、`src/resources/mod.rs`、`src/systems/game/mod.rs`、`src/systems/game/setup/{header,stage}.rs`、`src/plugins/mod.rs`、`src/main.rs` | 新增 `seat_beats`/`judge_match`/`rank_others` 纯函数、`SeatScore`/`PlayerFinish`/`MatchOutcome`/`StopOrderCounter`；回合守卫、5 张硬校验、至少 1 张才能停牌、轮转重写、庄家标识与结算结果 UI |
| 2026-12-22 | 测试累计 31 项 | `src/rules.rs` 17 + `systems/game/mod.rs` 5 + `play_tests.rs` 9 | `cargo test` 31/31 通过；新增「抢牌无效」「停牌后不能再要」「能产生胜负结果」「最后停牌不死循环」四项集成测试 |
| 2026-12-22 | 规则与回合重构收尾，形成基线提交 | 16 files changed, 1932 insertions | `develop` @ `7d34cee`；测试 33→35 全绿，warning 5→3 |
| 2026-12-22 | 完成 Bevy 0.14.2 → 0.20.1 升级（规则层保留、UI 层重写） | `Cargo.toml`/`Cargo.lock` + 11 个源文件，新增 `src/components/command.rs` | 35/35 测试通过、0 warning；依赖链 `windows 0.58` 冲突已解 |
| 2026-12-22 | 真实窗口冒烟 + 排版校正 | 菜单/对局截图（临时，在 `target/` 下） | 中文、hover、C/N/J、结算与牌堆计数均正常；修掉菜单溢出、按钮换行、牌堆断行 |
| 2026-12-23 | 落地豆子结算（阶段 2.4） | `src/rules.rs`、`src/resources/mod.rs`、`src/components/game.rs`、`src/constants.rs`、`src/systems/game/mod.rs`、`src/systems/game/setup/stage.rs`、`src/plugins/mod.rs`、`src/main.rs`（经 game_plugin 初始化） | 初始 100 豆、每注 10 豆逐对结算、跨轮累计、新局重置、面板实时显示、结算文本带变动；删除空壳 `MatchCoin`；`cargo test` 43/43 全绿（新增 6 项），真实窗口冒烟通过 |
| 2026-12-23 | 界面主题化与状态反馈（P0/P1/P2 全量，对应 5.6 / 5.2 / 5.3） | 新增 `src/theme.rs`、`src/components/ui.rs`、`src/systems/game/status.rs`、`src/systems/ui_anim.rs`、`src/systems/ui_modal.rs`、`src/systems/sound.rs` 与 `assets/cards`（55 PNG）、`assets/felt_pattern.png`、`assets/audio`（3 WAV）；改 `constants.rs`、`resources/mod.rs`、`plugins/mod.rs`、`main.rs`、`Cargo.toml`、`systems/*`、`README.md` | 启动全屏无边框、统一色板/按钮、结构化结算弹层与豆子飘字、状态徽章与对手卡背、AI 节奏延时、自写 UI 插值动画、退出确认与音效开关；规则层零改动；`cargo +stable-x86_64-pc-windows-gnu test --all-targets` 45/45 全绿、`check` 0 warning、debug 构建成功 |
| 2026-12-23 | 修复真实节奏下「没法要牌」竞态（对应 5.6 回归） | `src/resources/mod.rs`、`src/plugins/mod.rs`、`src/systems/game/mod.rs`、`src/systems/game/play_tests.rs`、`界面与体验优化方案.md` | `TurnWait` 增加 `advance_ready` 一次性令牌，仅 `display_pokers` 展示完置位、`next_player` 进入即消费；`tick_turn_wait` 与 `next_player` 同链；新增 `real_pace_draw_displays_before_advancing` 回归测试；`cargo +stable-x86_64-pc-windows-gnu test --all-targets` 46/46 全绿、`check` 0 warning、debug 构建成功 |
| 2026-12-23 | 收尾：代码质量、耗尽规则、文档一致（对应 3.2 / 3.3 / 4.2 / 4.4 / 5.5） | `src/main.rs`、`src/rules.rs`、`src/constants.rs`、`src/resources/mod.rs`、`src/components/game.rs`、`src/theme.rs`、`src/systems/game/mod.rs`、`src/systems/game/play_tests.rs`、`.github/workflows/rust.yml`、`README.md`、`ROADMAP.md` | 修 `never_loop` deny 级报错、删除空壳资源与 `#![allow(dead_code)]`、clippy 严格模式 0 告警并接入 CI；补牌堆耗尽测试；README 明确「暂不支持 WASM」；`test` 47/47 全绿、`clippy --all-targets -- -D warnings` 0 告警 |
| 2026-12-23 | 轮庄 + 全按钮单字母快捷键 | `src/rules.rs`、`src/resources/mod.rs`、`src/components/{ui,command}.rs`、`src/systems/game/{mod,status}.rs`、`src/systems/game/setup/{header,stage}.rs`、`src/systems/{menu,sound,ui_modal}.rs`、`src/plugins/mod.rs`、`src/constants.rs`、`README.md` | 庄家改由 `DealerSeat` 资源持有：庄家被闲家击败后按顺时针轮给下一位参与者（空位跳过），通吃则继续做庄；新局复位南家、R 重开沿用。菜单/对局/结算/退出确认/音效全部按钮带单字母键位，回车=当前界面主操作；新增 8 项测试，`test` 55/55 全绿、`clippy --all-targets -- -D warnings` 0 告警、debug 构建成功 |

---

## 六、下一步

1. **阶段 1.6 交互验收**：手动发到 10 / J / Q / K / 大小王 / 正好 10.5，确认显示点数与爆点行为符合 README（升级后已做真实对局冒烟，但没逐牌面覆盖）。
2. **阶段 4.3 Panic 界面**：`PANIC_FLAG` 在 panic hook 置位，但 Bevy 默认 system panic 会终止主循环，`OnEnter(AppState::Panic)` 实际不可达；若要可见错误页需改 panic 处理策略。
3. **可选重构**：`MatchState` 兼作座位与阶段，建议后续拆成 `Seat` / `Phase`；机器人策略写死 `point > 8`（5.1）。
4. **可选 WASM**：若日后要做浏览器版，需补齐 `wasm-bindgen` 依赖与入口导出，并验证音频/图片资产在 wasm32 下加载；另需为 `rand 0.8`（getrandom 0.2）打开 `js` feature，并把窗口配置换成 canvas 模式。