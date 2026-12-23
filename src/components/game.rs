use bevy::prelude::*;

use crate::MatchState;

#[derive(Component)]
pub struct OnGameScreen;

#[derive(Component, PartialEq, Eq)]
pub enum ButtonOnGamePage {
    BackMenuButton,    // 返回前页(B)
    ExitGameButton,    // 退出游戏(Q)
    RenewGameButton,   // 重新开始游戏(R)
    DealPokerButton,   // 给我发牌(N)
    StopDealingButton, // 跳过我（J)
}
/// 牌数，A 2,3,4,5,6,7,8,9, 10，J Q K
#[derive(Component, Debug, Clone, Copy)]
pub struct CardRank {
    pub rank: i8,
}

// 卡牌点数
#[derive(Component, Debug, Clone, Copy)]
pub struct CardPoint {
    pub point_type: PokerReducedPoint,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct CardType {
    pub suite: PokerSuiteEnum,
}

/// 红桃（Hearts）
/// 黑桃（Spades）
/// 方块（Diamonds）
/// 梅花（Clubs）
#[derive(Clone, Copy, Debug)]
pub enum PokerSuiteEnum {
    Spade,
    Heart,
    Diamond,
    Club,
    Joker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PokerReducedPoint {
    NaturalPoint(u8),
    HalfPoint, // 1/2
}

impl PokerReducedPoint {
    pub fn point(&self) -> f32 {
        match self {
            PokerReducedPoint::NaturalPoint(point) => *point as f32,
            PokerReducedPoint::HalfPoint => 0.5,
        }
    }
}

/// 由牌面 rank 推出该牌的点数。
///
/// README 规则：A~9 分别代表 1~9 点，其余牌（10、J、Q、K 与大小王）都是半点。
pub fn point_of_rank(rank: i8) -> PokerReducedPoint {
    match rank {
        1..=9 => PokerReducedPoint::NaturalPoint(rank as u8),
        _ => PokerReducedPoint::HalfPoint,
    }
}

#[derive(Component, Debug, Clone, Copy)]

pub struct PokerCard {
    pub rank: CardRank,
    pub point: CardPoint,
    pub suite: CardType,
}

impl PokerCard {
    pub fn new(rank: i8, suite: PokerSuiteEnum) -> Self {
        PokerCard {
            rank: CardRank { rank },
            suite: CardType { suite },
            point: CardPoint {
                point_type: point_of_rank(rank),
            },
        }
    }

    pub fn joker(big: bool) -> Self {
        Self {
            rank: CardRank { rank: if big { -1 } else { -2 } },
            suite: CardType { suite: PokerSuiteEnum::Joker },
            point: CardPoint { point_type: PokerReducedPoint::HalfPoint },
        }
    }
}

/// 一位玩家在某轮结束时的结算快照。
///
/// `stop_order` 是本轮内的停牌先后序号（越小越早）：当点数相同且都不是庄家时，
/// 按「率先到达这个点数的赢」来裁决。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatScore {
    pub point: f32,
    pub card_count: usize,
    pub busted: bool,
    pub stop_order: u64,
}

/// 记录参与者在这一轮的结果，轮次结束时用于判定胜负。
#[derive(Component, Debug, Clone, Copy)]
pub struct PlayerFinish {
    pub seat: MatchState,
    pub score: SeatScore,
}

/// 一轮结束后的结算结果文本
#[derive(Component, Debug)]
pub struct MatchResultShown;

/// 牌在生命周期中所处的位置。
///
/// `OnHand` 携带持有者，这样任意时刻都能回答「这张牌是谁手上的」，点数统计
/// 与胜负判定都以此为准，不再依赖 UI 文本反推。
#[derive(Component, Debug, PartialEq, Eq, Clone, Copy)]
pub enum PokerCardStatus {
    OnDeck,             // 初始化尚未洗牌
    OnTable,            // 牌在牌堆上
    OnHand(MatchState), // 牌在某个玩家手上
    Used,               // 牌已弃入废牌堆
}

impl std::fmt::Display for PokerReducedPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PokerReducedPoint::NaturalPoint(point) => write!(f, "{}", point),
            PokerReducedPoint::HalfPoint => write!(f, "0.5"),
        }
    }
}

/// 某位玩家面板上的豆子文本（数值来自 `SeatBeans` 资源，结算后刷新）
#[derive(Component, Debug)]
pub struct PlayerCoinShown(pub MatchState);

#[derive(Component, PartialEq, Eq)]
pub enum DeckArea {
    AVAIL,
    USED,
}

#[derive(Component, Debug)]
pub struct PlayerPointShown(pub MatchState);

/// 本轮不再行动、需要跳过的座位。
///
/// 这个标记同时表示两种情况，二者对轮转的效果相同：
/// 1. 该座位本局不存在（1/2 个对手时东、西不参与）；
/// 2. 该座位本轮已经停牌（主动停牌、爆点、拿满 5 张）。
///
/// 生命周期：由 `clear_round_records` 在进入对局/按 R 重开时整体清理重建。
#[derive(Component, Debug, Clone, Copy)]
pub struct SkipTurn(pub MatchState);

#[derive(Component, Debug)]
pub struct PokerCardTypeSlotWithIndex(pub u8);

#[derive(Component, Debug)]
pub struct PokerCardRankSlotWithIndex(pub u8);

#[derive(Component, Debug)]
pub struct SinglePokerAreaSlot(pub MatchState);
