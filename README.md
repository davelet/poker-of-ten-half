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

# 运行
```bash
cargo run
```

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
