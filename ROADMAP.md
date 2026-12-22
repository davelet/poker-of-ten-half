# 推十点半 — 优化与完善工作路径

> 维护日期：2026-12-22  
> 仓库：`E:\development-programs\rust\poker-of-ten-half`  
> 分支：`develop`，基线提交 `252a0f0`  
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
| 7 | 每轮弃牌入废牌堆，继续用剩余牌 | README | 牌进 Used 后不回收；牌堆耗尽直接 `Ended` | 部分实现 | 阶段 3 |
| 8 | 1/2/3 个对手可选 | 菜单 UI | 已修复：座位标记改由 `setup_match_seats` 在进入对局时按当前 `MatchPlayerCount` 重建，不再依赖 Startup | 已修复 | 阶段 2 ✅ |
| 9 | 键盘与按钮操作（C/Q/P/N/J/R/B） | 菜单/游戏 UI | 已实现 | 已实现 | 验收 |
| 10 | 字体与图标资源加载 | `assets/` | 资源写入 `FontAssets`/`ImageAssets` 但 UI 仍用 unsafe static | 部分实现 | 阶段 4 |
| 11 | debug 模式一键启动 | 本次需求 | `run-debug.bat` | 已实现 | 阶段 0 |
| 12 | 豆子/计分结算 | 代码有 `MatchCoin` 与 "豆子100" 文本 | 结算文本已实现（`MatchOutcome`），但豆子仍是硬编码文本，没有真正的加减分 | 部分实现 | 阶段 2 / 5 |
| 13 | Splash / Menu / Game / Panic 状态机 | 代码 | Panic 状态只有空 `exit_screen` | 部分实现 | 阶段 4 |
| 14 | WASM 运行 | README | 文档称 trunk + wasm-bindgen 方案失败；复核确认**当前不可运行**：`Cargo.toml` 未直接依赖 wasm-bindgen（仅作 bevy 的传递依赖）、源码无 `greet` 导出、`index.html` 引用的 `poker-of-ten-half.js` 与 `greet()` 均不存在。注：`wasm32-unknown-unknown` target 在 GNU 工具链上**已安装**，缺的是依赖与产物 | 不可运行 | 阶段 5 |
| 15 | 自动化测试 | 仓库现状 | 已有 15 项：`src/rules.rs` 10 项纯函数边界测试 + `systems/game/mod.rs` 5 项 ECS 回归测试（用 `MinimalPlugins` + `StatesPlugin` 驱动真实 `display_pokers`） | 部分实现 | 阶段 1 ✅ / 阶段 4 |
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
- [ ] 2.4 增加胜负结果 UI 与豆子结算：结果文本已实现（`MatchOutcome` → 桌面结果栏），**豆子仍是硬编码 "豆子100"**，待补加减分逻辑（`src/systems/game/setup/stage.rs:196`）
- [x] 2.5 修复对手数选择：座位标记改由 `setup_match_seats` 在 `OnEnter(AppState::Game)` 与重开时按当前 `MatchPlayerCount` 重建，不再依赖 Startup 生成的 `SkipTurn`
- [x] 2.6 修正 `waiting_deal_south` 检查 `SouthTurn` 但实际 spawn `DealingSouth` 的不一致
- [x] 2.7 去掉 `header.rs` 硬编码「双人对局」，改为「N个对手 · 你是庄家，平局算你赢」
- [x] 2.8 回合守卫：N/J 只在自己回合且未停牌时生效，杜绝抢牌；`deal_single_poker` 增加 5 张硬校验；`next_player` 重写轮转逻辑，修掉「其他三家停牌就整局判负」

**验收**：连续多轮不会全员永久出局；1/2/3 对手均可完整对局；每轮显示胜负；平局按庄家胜；无卡死轮次。

### 阶段 3 — 轮次与重开一致性（P1）

- [x] 3.1 `match_cleanup` 重置 `PokerCardStatus`、牌堆/废牌堆计数和 UI 文本；按 R 后可从干净状态再来一局
  - 说明：`DeckTable` 这个 Resource 在代码里从未被读写，本次未动它
- [ ] 3.2 定义牌堆耗尽规则：按 README「继续用剩下的牌」保留剩余牌；耗尽时选择洗回 Used 或明确结束本局并提示
- [ ] 3.3 验证从游戏返回菜单再进入、以及多轮连续游戏后状态一致
- [x] 3.4 修复 `update_stage` 与 `update_deck_area` 两套计数逻辑的重复/不一致
  - `update_stage` 改为按 `DeckArea` 组件分别统计 `OnTable`/`Used` 并按基准文案幂等重写（不再依赖查询顺序拼字符串），重开时可直接重复调用
- [x] 3.5 修复 `match_ended` 的提前 `break`：移除对 `OnTable` 的 `break`，改为遍历全部牌把 `OnHand` 一律转成 `Used`

**验收**：按 R、返回菜单、连续多轮后牌数不丢失不重复，UI 计数与实际牌状态一致。

### 阶段 4 — 稳定性与代码质量（P1）

- [ ] 4.1 完成资源安全重构：UI 改为读取 `FontAssets`/`ImageAssets`，移除 `HAN_FONT_OPTION`/`APP_ICON_IMAGE` 等 unsafe static，消除 `static_mut_refs` warning
  - 现状是**双写**而非「未迁移」：`splash.rs:15,21` 每次启动同时写入新 Resource 与旧 static，`resources/mod.rs:96,123` 仍读旧的 static。应删掉 static 写入侧，UI 只读 Resource
- [ ] 4.2 清理空脚手架：`exit.rs`、`MatchCoin`、`MatchPokerSuitCount`、`#[allow(dead_code)]`、未使用变量，目标 0 warning（当前 `cargo build` 实测 5 条 warning，已由阶段 1 的改动从 11 条降下来）
- [ ] 4.3 让 `PanicState` 真正置位，并把 `exit_screen` 做成可见错误页或安全退出，避免 panic 后窗口空转
- [ ] 4.4 CI 增加 `cargo clippy -- -D warnings`；确认 Linux 下构建仍通过
  - 注意：CI 已有 `cargo test --verbose` 步骤（`.github/workflows/rust.yml`），只是当前无测试可跑，不需要重复添加
- [ ] 4.5 补充 README：本地运行说明（含 GNU 工具链/`run-debug.bat`）、规则细节、庄家定义
  - GNU 工具链自包含（内置 `rust-lld`），无需 MSYS2/MinGW，README 不应再暗示需要装 MinGW

**验收**：`cargo build` 0 warning；`cargo test` 通过；panic 有用户可见反馈；文档与实现一致。

### 阶段 5 — 体验增强（P2，可选）

- [ ] 5.1 机器人策略可配置（当前 `point > 8` 停牌写死）
- [ ] 5.2 用真实牌面图片替换文字花色/点数显示
- [ ] 5.3 加入发牌/弃牌动画与简单音效
- [ ] 5.4 完善豆子下注与多局累计计分
- [ ] 5.5 WASM 构建：已复核为当前不可运行（`Cargo.toml` 未直接依赖 wasm-bindgen、源码无 `greet` 导出、`index.html` 引用的产物不存在；`wasm32-unknown-unknown` target 已装）。二选一——补齐依赖与导出并产出 `poker-of-ten-half.js`/`.wasm`，或在 README 中明确写「暂不支持 WASM」并删除误导性的构建说明

**验收**：按优先级取舍，不阻塞阶段 1~4 的交付。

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

---

## 六、下一步

1. **阶段 1.6 交互验收**：手动启动游戏，发到 10 / J / Q / K / 大小王 / 正好 10.5，确认显示点数与爆点行为符合 README（这是阶段 1 唯一未闭环的一项）。
2. **阶段 2.3 决策「庄家」是谁**：README 的平局规则依赖庄家概念，需要先定下来（建议固定南家/自己为庄家，与「先发牌的人」一致），再写进 README 与代码注释。
3. **阶段 2.2 实现胜负判定（已完成）**：`rules::seat_beats` 按 README 顺序比较——先判爆点（都爆庄家胜），点数大者胜，点数相同比牌数（多者胜），点数牌数都相同庄家胜；多个闲家都赢庄家时取 `rank_others` 名次最靠前者。
4. **阶段 2.1 收尾 `SkipTurn` 生命周期**：座位标记已与本轮跳过分离，剩下的「每轮开始清理上一轮跳过标记」依赖 2.2 的轮次结束判定，一并做。
5. **阶段 2.4 / 2.7**：胜负结果 UI 与豆子结算、`header.rs` 的硬编码「双人对局」。
