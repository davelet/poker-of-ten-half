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

## 庄家（轮庄）

庄家不固定：开局由**南家（玩家自己）**做庄，之后**庄家输了本轮就把庄按顺时针交给下一位参与者**（南 → 东 → 北 → 西 → 南；1/2 个对手时空位自动跳过）。庄家赢过所有闲家（通吃）则继续做庄。

庄家的优势是：点数、牌数都完全相同（平局）时直接判庄家赢；双方都爆点时也是庄家赢。

多个对手时，庄家要赢过每一个闲家才算庄家胜；只要有一个闲家赢过庄家，就判该闲家胜，同时庄家轮转。

界面顶部金色徽章显示当前庄家（如「庄：你」「庄：东」），座位名旁标「（庄）」；结算弹层里标的是**本轮**做庄的那一家。按 R 重开本轮不换庄，从菜单开新局才复位到南家。

## 轮次

每轮结束手中的牌都弃入废牌堆，按 R 重新开始（整副牌重新洗过）。

## 豆子（计分）

- 每位玩家开局 100 豆，面板上实时显示；
- 每轮庄家与**每个闲家单独对赌 10 豆**：赢下对方收一注，输给对方赔一注；多个闲家互不结算；
- 平局按庄家胜处理，同样结算一注；
- 按 R 重开本轮**不清零**，豆子跨轮累计；从菜单开新局才重置回 100；
- 豆子可以为负（欠豆继续玩）；结算文本会标注各家本轮变动（如「豆+10」）。

## 操作

所有按钮都有**单字母快捷键**（不叠加 Ctrl/Alt/Shift 这类功能键），回车等于当前界面的主操作。

| 场景 | 按键 | 按钮 |
|------|------|------|
| 菜单 | `P` 加一个对手、`M` 减一个对手、`C` / 回车 开局、`Q` 退出 | 「− M」「+ P」「来一局 C」「退出 Q」 |
| 对局 | `N` / 回车 要一张牌、`J` 停牌、`R` 重开本轮、`B` 返回菜单、`Q` 退出、`S` 音效开关 | 「要一张牌 N」「我牌够了 J」「返回菜单 B」「重新开始 R」「退出 Q」「音效：开 S」 |
| 结算弹层 | `R` / 回车 再来一轮、`B` 返回菜单 | 「再来一轮 R」「返回菜单 B」 |
| 退出确认 | `Y` / 回车 确认退出、`N` / `Esc` 取消 | 「确认退出 Y」「取消 N」 |

鼠标与键盘都能操作；按钮为琥珀金主按钮 + 灰绿描边次按钮，悬停 120ms 渐变提亮/淡金底，按钮文案直接带键位、菜单底部与对局底栏再列一行完整快捷键。启动即全屏无边框（铺满当前显示器，无标题栏）；若切回窗口模式，最小尺寸锁 1280×720，确保牌桌布局不溢出，按 `Q` 可随时退出（会弹「确认退出？」，`N` / `Esc` 取消）。

## 界面与反馈

- **牌面**：54 张程序化绘制的牌面图 + 卡背；自己手牌翻明，对手手牌只显示卡背与张数；
- **状态**：当前行动座位金色呼吸描边 +「行动中」徽章，爆点「爆」红框，停牌「停」灰徽章；点数 ≥10 金色、爆点红色；
- **结算**：逐家点数/张数/胜负/豆变动弹层，豆子 +10/−10 上浮飘字；`R` 再来一轮、`B` 返回菜单；
- **音效**：发牌沙声、按钮点击、结算和弦（程序合成 WAV），顶栏「音效：开 S」或按 `S` 可随时静音；
- **节奏**：AI 出牌每张间隔 150ms，方便看清每家依次拿牌。

详见 `界面与体验优化方案.md`。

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

# WASM（浏览器运行）

支持编译到 `wasm32-unknown-unknown`，在浏览器里直接玩。资源沿用相对路径 `assets/`，因此兼容 GitHub Pages 的子路径部署（如 `https://<用户>.github.io/<仓库>/`）。Web 端固定 1280×720 逻辑分辨率，由 `index.html` 按浏览器视口等比缩放；浏览器音频策略要求先点击或按键才会出声。

本地构建（Windows 双击 `build-wasm.bat`，Linux / macOS 运行 `./build-wasm.sh`）：

```bash
rustup target add wasm32-unknown-unknown
# 版本必须与 Cargo.lock 中的 wasm-bindgen 一致（当前 0.2.130）
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir web --out-name poker-of-ten-half \
    target/wasm32-unknown-unknown/release/poker-of-ten-half.wasm
cp index.html web/
cp -r assets web/
touch web/.nojekyll
python -m http.server 8080 --directory web   # 打开 http://localhost:8080/
```

> 注意：WASM 必须通过 HTTP 静态服务器访问，不能直接双击 `file://` 打开（`fetch` 与 ES module 受浏览器限制）。

# 发布与在线试玩（GitHub Actions）

- `.github/workflows/rust.yml`：推送或 PR 到 `develop` 时执行桌面端测试、Clippy 与 WASM 编译检查。
- `.github/workflows/release.yml`：**每次推送任意 tag**（例如 `git tag release-0.3 && git push origin release-0.3`）自动完成：
  1. 编译打包 Windows x86_64（`.zip`）、Linux x86_64 与 macOS arm64（`.tar.gz`），压缩包内含可执行文件与 `assets/`；
  2. 编译 WebAssembly，生成完整静态站点（`index.html` + JS/WASM + `assets/` + `.nojekyll`）并打包为 `-web.zip`；
  3. 基于该 tag 创建 GitHub Release，附上全部压缩包；
  4. 将 Web 版部署到 GitHub Pages，可直接在线游玩。

启用在线试玩需要在仓库做一次性配置：

1. **Settings → Pages → Build and deployment → Source** 选择 **GitHub Actions**；
2. **Settings → Actions → General → Workflow permissions** 选择 **Read and write permissions**（用于自动创建 Release；Pages 部署由工作流中的 `id-token: write` 授权）。

配置后推送一个 tag，部署完成即可访问 `https://davelet.github.io/poker-of-ten-half/`（按实际用户名/仓库名替换）。
