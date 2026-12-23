# “推十点半”纸牌游戏

这是我小时候玩的一种纸牌游戏。规则如下。

## 牌面点数

- A 到 9 分别代表 1 到 9 点；
- 10、J、Q、K 和大小王都是半点。

## 行动

- 玩家轮流要牌，顺序是 南（自己）→ 东 → 北 → 西；
- 每个人最多要 5 张牌；
- 没超过十点半、且不足 5 张时可以主动停牌（按 J），其他家会一直拿到自己停牌为止；
- 每人至少要 1 张牌才能停牌（一张牌都不拿就是 0 点，不允许 0 点停牌）。

## 胜负

- 点数超过十点半（严格大于 10.5）就是爆点，爆掉的一方本轮直接输，正好 10.5 不算爆；
- 双方都没爆点时，**不超过十点半、点数大的一方赢**（越接近 10.5 越好）；
- 点数相同时，**牌多的一方赢**（都到 10.5 时，5 张牌的优先赢）；
- 点数、牌数都相同时，庄家赢；
- 点数、牌数都相同而且都不是庄家时，率先拿到这个点数（先停牌）的一方赢；
- 双方都爆点时，庄家赢。

## 庄家

这是离线单机游戏，庄家固定是**南家，也就是玩家自己**。庄家的优势是：点数、牌数都完全相同（平局）时直接判庄家赢；双方都爆点时也是庄家赢。
界面顶部会提示「你是庄家，平局算你赢」。

多个对手时，庄家要赢过每一个闲家才算庄家胜；只要有一个闲家赢过庄家，就判该闲家胜。

## 轮次

每轮结束手中的牌都弃入废牌堆，按 R 重新开始（整副牌重新洗过）。

## 豆子（计分）

- 每位玩家开局 100 豆，面板上实时显示；
- 每轮庄家与**每个闲家单独对赌 10 豆**：赢下对方收一注，输给对方赔一注；多个闲家互不结算；
- 平局按庄家胜处理，同样结算一注；
- 按 R 重开本轮**不清零**，豆子跨轮累计；从菜单开新局才重置回 100；
- 豆子可以为负（欠豆继续玩）；结算文本会标注各家本轮变动（如「豆+10」）。

## 操作

| 场景 | 按键 | 按钮 |
|------|------|------|
| 菜单 | `P` 切换对手数量、`C` 开局、`Q` 退出 | 「对手数量」「来一局」「退出程序」 |
| 对局 | `N` 要一张牌、`J` 停牌、`R` 重开本轮、`B` 返回菜单、`Q` 退出 | 「发一张牌」「我牌够了」「重新开始」「返回前页」「退出程序」 |

鼠标与键盘都能操作；鼠标悬停按钮会变绿。

## 技术栈

- **Bevy 0.20.1**（2026-10 发布），启用 `complex_script_segmentation`（CJK 换行依赖 ICU，避免未启用时的运行时告警）
- Rust stable 1.97.1，Windows 使用 `stable-x86_64-pc-windows-gnu` 工具链（本机 MSVC 缺 `link.exe`）
- 除 Bevy 外仅依赖 `rand 0.8.5`

> 项目最初基于 Bevy 0.14.2（2024-09）。0.14 → 0.20 跨 6 个破坏性版本，规则层（`src/rules.rs`、`src/components/game.rs`）保持原样，只重写了 UI/输入层（Bundle 迁移到 `Node`/`ImageNode`、`TextStyle` 迁移到 `TextFont`+`TextColor`、`Interaction` 迁移到 `Button`+`Hovered`+`Message` 命令通道）。

# 运行
```bash
cargo run
```

Windows 下也可以直接双击 `run-debug.bat`，或者双击 `run.bat`（默认启动 debug 模式，`run.bat release` 走 release 模式；`run.bat -h` 查看帮助）。`run.bat` 会自动补齐 `CARGO_HOME` / `RUSTUP_HOME` / `BEVY_ASSET_ROOT`，并在找不到 GNU 工具链时回退到默认工具链。两者内部都走 `cargo run`，因此资源目录能正确解析。若直接双击 `target\debug\poker-of-ten-half.exe`，需要先设置 `BEVY_ASSET_ROOT` 指向项目根目录，否则找不到 `assets/`。

# WASM
```bash
cargo install wasm-server-runner

export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-server-runner

cargo run --target wasm32-unknown-unknown

```


但是使用`wasm-bindgen`搭配`trunk`会不成功，加载不了静态资源。
```bash
rustup target add wasm32-unknown-unknown

cargo build --target wasm32-unknown-unknown --release

wasm-bindgen --out-dir ./out --target web target/wasm32-unknown-unknown/release/poker-of-ten-half.wasm

trunk serve
```
