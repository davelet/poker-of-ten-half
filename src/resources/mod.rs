use std::time::Duration;

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};

use crate::rules::{INITIAL_BEANS, MatchWinner, SEAT_ORDER};

pub mod prelude {
    pub use super::*;
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum AppState {
    #[default]
    Splash,
    Menu,
    Game,
    Panic,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum MatchState {
    #[default]
    // Deal,      // 发牌
    SouthTurn, // 自己的轮次（等待操作）
    DealingSouth, // 给自己发牌
    EastTurn,     // 右手边轮次
    NorthTurn,    // 对面的轮次
    WestTurn,     // 左手边轮次
    Ended,        // 游戏结束
    Idle,         // 等待发牌
}

impl MatchState {
    /// 座位的中文名，用于界面与结算文本
    pub fn short_name(self) -> &'static str {
        match self {
            MatchState::DealingSouth => "南",
            MatchState::EastTurn => "东",
            MatchState::NorthTurn => "北",
            MatchState::WestTurn => "西",
            _ => "?",
        }
    }
}

/// 本轮内的停牌先后计数器。
///
/// 每次有人停牌（主动停牌、爆点、拿满 5 张）就分配一个递增序号，
/// 用来裁决「点数相同且都不是庄家时，率先到达这个点数的人赢」。
#[derive(Resource, Default)]
pub struct StopOrderCounter {
    pub next: u64,
}

/// 牌堆 / 废牌堆数量。
///
/// 界面文案只从这里生成，禁止再从 UI 文本反推数字（那条路在改文案时会静默坏掉）。
/// 权威来源仍是 `PokerCardStatus`：`update_stage` 会按实体状态全量重算并写回本资源。
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct DeckCount {
    pub avail: i32,
    pub used: i32,
}

impl DeckCount {
    /// 按当前状态重算（进局、重开洗牌后调用）
    pub fn sync(&mut self, on_table: usize, used: usize) {
        self.avail = on_table as i32;
        self.used = used as i32;
    }

    /// 从牌堆发出一张
    pub fn take_one(&mut self) {
        self.avail -= 1;
    }

    /// 若干张弃入废牌堆（手牌 → 废牌，不动牌堆计数）
    pub fn discard(&mut self, count: usize) {
        self.used += count as i32;
    }

    /// 重开整副牌：全部回到牌堆
    pub fn reset_full(&mut self, total: usize) {
        self.sync(total, 0);
    }
}

/// 当前庄家座位（轮庄）。
///
/// 开局由南家做庄；每轮结束后，如果庄家被闲家击败，庄家按 `SEAT_ORDER`
/// 顺时针轮给下一位参与者（空位跳过）。按 R 重开本轮不清空（庄家跨轮延续），
/// 从菜单开新对局才复位到 `rules::START_DEALER`。
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DealerSeat(pub MatchState);

impl Default for DealerSeat {
    fn default() -> Self {
        Self(crate::rules::START_DEALER)
    }
}

/// 某位玩家在一轮结算中的结构化结果，供结算弹层逐行着色显示
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatResult {
    pub seat: MatchState,
    pub point: f32,
    pub card_count: usize,
    pub busted: bool,
    pub delta: i32,
    pub is_winner: bool,
}

/// 一轮结束后的结算结果，供界面显示
#[derive(Resource, Default, Debug, Clone)]
pub struct MatchOutcome {
    /// 结果文本（保留向后兼容，日志与旧测试继续使用）
    pub text: String,
    /// 本轮赢家
    pub winner: Option<MatchWinner>,
    /// 本轮的庄家座位（结算后庄家可能已经轮转，这里锁定本轮做庄的那一家）
    pub dealer: Option<MatchState>,
    /// 逐家结构化结果（结算弹层的数据源）
    pub seats: Vec<SeatResult>,
}

impl MatchOutcome {
    /// 清空结算结果（进入新对局或重开时调用）
    pub fn reset(&mut self) {
        self.text.clear();
        self.winner = None;
        self.dealer = None;
        self.seats.clear();
    }
}

/// AI 出牌节奏（P2 前置 4.1）：牌间延时与换人延时。
/// 集成测试注入 `TurnPace::ZERO` 以保持紧循环。
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnPace {
    pub card: Duration,
    pub turn: Duration,
}

impl Default for TurnPace {
    fn default() -> Self {
        Self {
            card: Duration::from_millis(150),
            turn: Duration::from_millis(300),
        }
    }
}

impl TurnPace {
    pub const ZERO: Self = Self { card: Duration::ZERO, turn: Duration::ZERO };

    pub fn is_zero(&self) -> bool {
        self.card.is_zero() && self.turn.is_zero()
    }
}

/// 轮转等待计时器：发牌展示结束后等待 `TurnPace` 再推进下一位。
///
/// `advance_ready` 是「本轮展示已完成、允许推进下一家」的一次性令牌：
/// 只有 `display_pokers` 会置位，`next_player` 一进入就消费。
/// 这样「发牌刚发起、尚未展示」的那一帧绝不会被 `next_player` 抢跑，
/// 避免 `MatchState` 与 `DealPokerInMatch` 错位、玩家牌显示到别家卡槽。
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct TurnWait {
    pub remaining: Duration,
    pub advance_ready: bool,
}

impl TurnWait {
    pub fn start(&mut self, duration: Duration) {
        self.remaining = duration;
        self.advance_ready = true;
    }

    pub fn reset(&mut self) {
        self.remaining = Duration::ZERO;
        self.advance_ready = false;
    }

    /// `next_player` 进入时消费令牌，防止同帧或下一帧重复推进
    pub fn consume(&mut self) {
        self.remaining = Duration::ZERO;
        self.advance_ready = false;
    }

    /// 展示完成且等待时间已到，才允许推进下一家
    pub fn ready(&self) -> bool {
        self.advance_ready && self.remaining.is_zero()
    }
}

/// 上一帧结算前的豆子快照，用于生成 +10 / −10 飘字（F6）
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct LastBeans(pub SeatBeans);

/// 当前打开的弹层种类；键盘输入按种类守卫（F5 结算弹层 / F8 退出确认）
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiModalOpen {
    #[default]
    None,
    Result,
    ExitConfirm,
}

impl UiModalOpen {
    pub fn is_open(self) -> bool {
        self != Self::None
    }
}

/// 音量开关（F2 音效）：关闭时把 `GlobalVolume` 设为 0
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SoundEnabled(pub bool);

/// 各家的豆子数（计分），按 `rules::SEAT_ORDER` 排列。
///
/// 生命周期：
/// - 每轮结束由 `match_ended` 按 `rules::bean_deltas` 逐对结算加减；
/// - 按 R 重开本轮**不清零**（跨轮累计）；
/// - 从菜单进入新对局时由 `setup_match_seats` 重置回 `INITIAL_BEANS`。
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeatBeans {
    pub beans: [i32; SEAT_ORDER.len()],
}

impl Default for SeatBeans {
    fn default() -> Self {
        SeatBeans { beans: [INITIAL_BEANS; SEAT_ORDER.len()] }
    }
}

impl SeatBeans {
    /// 某个座位当前的豆子数
    pub fn of(&self, seat: MatchState) -> i32 {
        SEAT_ORDER
            .iter()
            .position(|s| *s == seat)
            .map(|idx| self.beans[idx])
            .unwrap_or(0)
    }

    /// 重置回初始豆子（开新对局时调用）
    pub fn reset(&mut self) {
        *self = SeatBeans::default();
    }

    /// 应用一轮的豆子增量
    pub fn apply(&mut self, deltas: &[i32; SEAT_ORDER.len()]) {
        for (bean, delta) in self.beans.iter_mut().zip(deltas.iter()) {
            *bean += delta;
        }
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum DealPokerInMatch {
    Deal,
    #[default]
    End,
}

#[derive(Component)]
pub struct DealingPokerRecord;

#[derive(Resource, Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum MatchPlayerCount {
    One = 1,
    #[default]
    Two = 2,
    Three = 3,
}

impl MatchPlayerCount {
    pub fn as_str(&self) -> &'static str {
        match self {
            MatchPlayerCount::One => "1个对手",
            MatchPlayerCount::Two => "2个对手",
            MatchPlayerCount::Three => "3个对手",
        }
    }

    /// 对手数量（用于按钮/标题里的短标签，避免出现「对手数量: 2个对手」这种重复措辞）
    pub fn count(&self) -> u8 {
        match self {
            MatchPlayerCount::One => 1,
            MatchPlayerCount::Two => 2,
            MatchPlayerCount::Three => 3,
        }
    }
    
    pub fn all() -> [MatchPlayerCount; 3] {
        [MatchPlayerCount::One, MatchPlayerCount::Two, MatchPlayerCount::Three]
    }
}

#[derive(Resource, Deref, DerefMut)]
pub struct SplashTimer {
    pub timer: Timer,
}

/// 界面文本的统一样式（字体 / 字号 / 颜色）。
///
/// 0.19 起 Bevy 文本改用 Parley：字体与字号不再是 `TextStyle`，而是 `TextFont` 上的
/// `FontSource` + `FontSize`。这里把三件事收成一个可链式构造的样式对象，
/// 调用方拿 `.text("...")` 就能得到一个完整的文本 bundle。
#[derive(Clone, Debug)]
pub struct HanTextStyle {
    pub font: FontSource,
    pub font_size: FontSize,
    pub color: Color,
}

impl Default for HanTextStyle {
    fn default() -> Self {
        // Splash 阶段把字体写进 OnceLock；测试或极早期调用则退回 Bevy 默认字体。
        Self {
            font: crate::constants::HAN_FONT.get().cloned().map(FontSource::from).unwrap_or_default(),
            font_size: FontSize::Px(crate::theme::FONT_BODY),
            color: Color::WHITE,
        }
    }
}

impl HanTextStyle {
    pub fn with_font_size(mut self, font_size: f32) -> Self {
        self.font_size = FontSize::Px(font_size);
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// 文本组件需要的字体部分
    pub fn text_font(&self) -> TextFont {
        TextFont { font: self.font.clone(), font_size: self.font_size, ..default() }
    }

    /// 直接产出一个可 `spawn` 的文本 bundle（Text + TextFont + TextColor）
    pub fn text(&self, content: impl Into<String>) -> impl Bundle {
        (Text::new(content.into()), self.text_font(), TextColor(self.color))
    }
}

pub struct IconLoader(pub ImageNode);

impl Default for IconLoader {
    fn default() -> Self {
        Self(ImageNode::new(crate::constants::ICON_IMAGE.get().cloned().unwrap_or_default()))
    }
}

impl IconLoader {
    pub fn get_image(&self) -> ImageNode {
        self.0.clone()
    }
}
