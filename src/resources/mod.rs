use bevy::prelude::*;

use crate::components::prelude::PokerCard;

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

pub struct HanTextStyle(pub TextStyle);

impl Default for HanTextStyle {
    fn default() -> Self {
        if let Some(hf) = unsafe { crate::constants::HAN_FONT_OPTION.clone() } {
            return Self(TextStyle { font: hf, ..Default::default() });
        }
        Self(TextStyle { ..Default::default() })
    }
}

impl HanTextStyle {
    pub fn with_font_size(&mut self, font_size: f32) -> &mut Self {
        self.0.font_size = font_size;
        self
    }

    pub fn with_color(&mut self, color: Color) -> &mut Self {
        self.0.color = color;
        self
    }

    pub fn get_style(&self) -> TextStyle {
        self.0.clone()
    }
}

pub struct IconLoader(pub UiImage);

impl Default for IconLoader {
    fn default() -> Self {
        if let Some(hf) = unsafe { crate::constants::APP_ICON_IMAGE.clone() } {
            return Self(UiImage::new(hf));
        }
        Self(Default::default())
    }
}

impl IconLoader {
    pub fn get_image(&self) -> UiImage {
        self.0.clone()
    }
}
