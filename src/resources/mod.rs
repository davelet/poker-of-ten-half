use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};

use crate::components::prelude::PokerCard;
use crate::rules::{INITIAL_BEANS, SEAT_ORDER};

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

/// 一轮结束后的结算结果，供界面显示
#[derive(Resource, Default, Debug, Clone)]
pub struct MatchOutcome {
    /// 结果文本
    pub text: String,
    /// 本轮赢家
    pub winner: Option<crate::rules::MatchWinner>,
}

impl MatchOutcome {
    /// 清空结算结果（进入新对局或重开时调用）
    pub fn reset(&mut self) {
        self.text.clear();
        self.winner = None;
    }
}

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

#[derive(Resource, PartialEq, Eq, Clone, Copy, Debug)]
pub enum MatchPlayerCount {
    One = 1,
    Two = 2,
    Three = 3,
}

impl Default for MatchPlayerCount {
    fn default() -> Self {
        MatchPlayerCount::Two
    }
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

#[derive(Resource)]
pub enum MatchPokerSuitCount {
    One = 1,
    Two = 2,
    Three = 3,
}

#[derive(Resource, Deref, DerefMut)]
pub struct SplashTimer {
    pub timer: Timer,
}

#[derive(Resource)]
pub struct DeckTable {
    pub on_table: Vec<PokerCard>,
    pub off_table: Vec<PokerCard>,
}

impl Default for DeckTable {
    fn default() -> Self {
        Self { on_table: Default::default(), off_table: Default::default() }
    }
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
            font_size: FontSize::Px(24.0),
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
