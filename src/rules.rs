//! 「推十点半」的纯规则逻辑。
//!
//! 本模块不依赖 Bevy ECS，只包含常量与纯函数，便于用单元测试把规则钉死。
//! 规则来源见 README：
//! - 牌面 A~9 分别代表 1~9 点，其余牌（10、J、Q、K 与大小王）都是半点；
//! - 玩家轮流要牌，最多要 5 张；
//! - 点数超过 10.5 半即爆点，本轮直接判负。
//!
//! 胜负规则（README「胜负规则」一节）：
//! - 超过十点半的一方直接输；双方都爆点时庄家赢；
//! - 都没爆点时，点数**大**者赢；
//! - 点数相同，牌多的人赢（5 张牌优先）；
//! - 点数、牌数都相同，庄家赢；都不是庄家则率先到达这个点数的人赢。

use crate::components::prelude::{PokerCard, SeatScore};
#[cfg(test)]
use crate::components::prelude::PokerReducedPoint;
use crate::MatchState;

/// 点数比较方向。
///
/// `true` = 点数大者赢（当前规则），`false` = 点数小者赢。
/// 只在这一处切换，胜负判定与机器人策略会一起跟着变。
pub const HIGHER_POINT_WINS: bool = true;

/// 开局庄家：南家（离线单机，第一轮由玩家自己做庄）。
///
/// 之后庄家随败者轮转，当前庄家由 `resources::DealerSeat` 持有，
/// 这里只作为「开新对局」时的复位值。
pub const START_DEALER: MatchState = MatchState::DealingSouth;

/// 本轮的行动顺序：南（玩家自己）→ 东 → 北 → 西。
///
/// 玩家的座位用 `DealingSouth` 表示（手牌归属与停牌标记都记在它上面），
/// 界面上「等玩家操作」的状态则是 `SouthTurn`。
pub const SEAT_ORDER: [MatchState; 4] = [
    MatchState::DealingSouth,
    MatchState::EastTurn,
    MatchState::NorthTurn,
    MatchState::WestTurn,
];

/// 玩家（南家）在 `SEAT_ORDER` 里的下标
pub const PLAYER_SEAT_INDEX: usize = 0;

/// 某个对手数量下，哪些座位真正参与本轮（下标按 `SEAT_ORDER`）。
///
/// 1 个对手：南 / 东；2 个对手：南 / 东 / 北；3 个对手：四家全上。
pub fn participating_seats(player_count: u8) -> [bool; SEAT_ORDER.len()] {
    let mut seats = [false; SEAT_ORDER.len()];
    for (idx, seat) in SEAT_ORDER.iter().enumerate() {
        seats[idx] = match *seat {
            MatchState::DealingSouth | MatchState::EastTurn => true,
            MatchState::NorthTurn => player_count >= 2,
            MatchState::WestTurn => player_count >= 3,
            _ => false,
        };
    }
    seats
}

/// 庄家轮转：按 `SEAT_ORDER` 顺时针把庄交给下一位还在局里的座位。
///
/// 只在不存在的座位（1/2 个对手时的空位）上跳过，不会把庄交给空位。
pub fn next_dealer(current: MatchState, participating: &[bool; SEAT_ORDER.len()]) -> MatchState {
    let current_idx = SEAT_ORDER.iter().position(|s| *s == current).unwrap_or(0);
    for step in 1..=SEAT_ORDER.len() {
        let idx = (current_idx + step) % SEAT_ORDER.len();
        if participating[idx] {
            return SEAT_ORDER[idx];
        }
    }
    current
}

/// 庄家的界面称谓：玩家自己做庄时叫「你」，其余用座位名。
pub fn dealer_name(seat: MatchState) -> &'static str {
    match seat {
        MatchState::DealingSouth => "你",
        other => other.short_name(),
    }
}

/// 把停牌标记整理成按 `SEAT_ORDER` 排列的停牌表。
pub fn skip_flags<'a>(marks: impl Iterator<Item = &'a MatchState>) -> [bool; SEAT_ORDER.len()] {
    let mut flags = [false; SEAT_ORDER.len()];
    for mark in marks {
        for (i, seat) in SEAT_ORDER.iter().enumerate() {
            if *mark == *seat {
                flags[i] = true;
            }
        }
    }
    flags
}

/// 找出当前座位之后的第一个还没停牌的座位；全员停牌返回 `None`（本轮结束）。
///
/// 从当前座位的下一个开始顺时针找，会绕回开头——所以当某个座位是本轮
/// 唯一还在玩的人时，下一个行动者就是它自己。
pub fn next_active_seat(current: MatchState, skipped: &[bool; SEAT_ORDER.len()]) -> Option<MatchState> {
    if skipped.iter().all(|s| *s) {
        return None;
    }
    let current_idx = SEAT_ORDER.iter().position(|s| *s == current).unwrap_or(0);
    for step in 1..=SEAT_ORDER.len() {
        let idx = (current_idx + step) % SEAT_ORDER.len();
        if !skipped[idx] {
            return Some(SEAT_ORDER[idx]);
        }
    }
    None
}

/// 单手最多可以持有的牌数
pub const MAX_HAND_CARDS: usize = 5;

/// 爆点阈值：点数严格大于 10.5 半才算爆点，正好 10.5 半是合法点数
pub const BUST_POINT: f32 = 10.5;

/// 对手（机器人）的自动停牌阈值。
///
/// 点数达到这个值就不再要牌：点数越高，再要一张牌爆掉的概率越大
/// （8 点时约有四成概率爆点），不划算。
pub const BOT_STOP_POINT: f32 = 8.0;

/// 整局的胜负结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MatchWinner {
    /// 庄家胜（玩家自己）
    Dealer,
    /// 闲家胜
    Seat(MatchState),
}

/// 判断 `a` 是否胜过 `b`。
///
/// 裁决顺序：
/// 1. 爆点优先——爆点的一方直接输；双方都爆点时按平局处理（庄家优先，其次先到者）；
/// 2. 比较点数，按 `HIGHER_POINT_WINS` 决定大者赢还是小者赢；
/// 3. 点数相同——牌多的人赢（5 张牌优先）；
/// 4. 点数、牌数都相同——庄家赢；都不是庄家时，先到达这个点数（`stop_order` 更小）的人赢。
pub fn seat_beats(a: &SeatScore, b: &SeatScore, a_is_dealer: bool, b_is_dealer: bool) -> bool {
    match (a.busted, b.busted) {
        (true, true) => return tie_break(a, b, a_is_dealer, b_is_dealer),
        (true, false) => return false,
        (false, true) => return true,
        (false, false) => {},
    }

    // 点数比较：不超过十点半时，点数大者赢
    if (a.point - b.point).abs() > f32::EPSILON {
        return if HIGHER_POINT_WINS { a.point > b.point } else { a.point < b.point };
    }

    // 点数相同：牌多的人赢
    if a.card_count != b.card_count {
        return a.card_count > b.card_count;
    }

    tie_break(a, b, a_is_dealer, b_is_dealer)
}

/// 点数相同时的裁决：庄家优先；都不是庄家则先到达者胜。
fn tie_break(a: &SeatScore, b: &SeatScore, a_is_dealer: bool, b_is_dealer: bool) -> bool {
    if a_is_dealer != b_is_dealer {
        return a_is_dealer;
    }
    a.stop_order < b.stop_order
}

/// 整局判定：庄家要击败所有闲家才算庄家胜。
///
/// 只要有闲家赢过庄家，就判该闲家胜；多个闲家都赢庄家时，
/// 取 `rank_others` 名次最靠前的一位（点数大者优先，见 README「多个对手」）。
pub fn judge_match(dealer: &SeatScore, others: &[(MatchState, SeatScore)]) -> MatchWinner {
    // 多个闲家都赢庄家时，名次最靠前的那位才是本轮赢家。
    // 不能按「谁先停牌」返回，否则会出现「东 9.5 先停、北 10.5 后停，却判东胜」。
    if let Some((seat, score)) = rank_others(others).first() {
        if !seat_beats(dealer, score, true, false) {
            return MatchWinner::Seat(*seat);
        }
    }
    MatchWinner::Dealer
}

/// 闲家之间的名次：点数大者靠前，爆点垫底；点数相同牌多者靠前，再相同先到者靠前。
pub fn rank_others(others: &[(MatchState, SeatScore)]) -> Vec<(MatchState, SeatScore)> {
    let mut ranked: Vec<(MatchState, SeatScore)> = others.to_vec();
    ranked.sort_by(|(_, a), (_, b)| {
        a.busted.cmp(&b.busted).then_with(|| {
            let (x, y) = if HIGHER_POINT_WINS { (b.point, a.point) } else { (a.point, b.point) };
            x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
        }).then_with(|| b.card_count.cmp(&a.card_count)).then_with(|| a.stop_order.cmp(&b.stop_order))
    });
    ranked
}

/// 累计一组牌的总点数
pub fn hand_point(cards: &[&PokerCard]) -> f32 {
    cards.iter().map(|c| c.point.point_type.point()).sum()
}

/// 手牌里是否含半点牌（10、J、Q、K 与大小王）。
#[cfg(test)]
pub fn hand_has_half_point(cards: &[&PokerCard]) -> bool {
    cards.iter().any(|c| c.point.point_type == PokerReducedPoint::HalfPoint)
}

/// 累计一组点数的总点数
#[cfg(test)]
pub fn sum_points(points: &[PokerReducedPoint]) -> f32 {
    points.iter().map(|p| p.point()).sum()
}

/// 是否爆点（点数超过十点半）
pub fn is_bust(point: f32) -> bool {
    point > BUST_POINT
}

/// 手牌是否已经拿满 5 张
pub fn is_full(card_count: usize) -> bool {
    card_count >= MAX_HAND_CARDS
}

/// 每位玩家的初始豆子数
pub const INITIAL_BEANS: i32 = 100;

/// 每轮庄家与每个闲家单独对赌的注额。
///
/// 结算是逐对进行的：庄家赢下某个闲家就从该闲家赢取一注，输给某个闲家
/// 就赔一注；多个闲家互不结算。豆子允许变负（欠豆继续玩），
/// 按 R 重开本轮不清零，从菜单开新局才重置回初始值。
pub const ROUND_BET: i32 = 10;

/// 本轮各家豆子增量（下标按 `SEAT_ORDER` 排列）。
///
/// 庄家与每个闲家单独对赌一注 `ROUND_BET`：赢了收一注、输了赔一注。
/// 未参与的座位（1/2 个对手时的空位）不进结算，增量保持 0。
/// 增量总和恒为 0——豆子只在玩家之间转移，不会凭空增减。
pub fn bean_deltas(
    dealer_seat: MatchState,
    dealer: &SeatScore,
    others: &[(MatchState, SeatScore)],
) -> [i32; SEAT_ORDER.len()] {
    let mut deltas = [0i32; SEAT_ORDER.len()];
    let dealer_idx = SEAT_ORDER.iter().position(|s| *s == dealer_seat).unwrap_or(0);
    for (seat, score) in others {
        let Some(idx) = SEAT_ORDER.iter().position(|s| s == seat) else { continue };
        if seat_beats(dealer, score, true, false) {
            deltas[dealer_idx] += ROUND_BET;
            deltas[idx] -= ROUND_BET;
        } else {
            deltas[dealer_idx] -= ROUND_BET;
            deltas[idx] += ROUND_BET;
        }
    }
    deltas
}

/// 新发的牌应落在的卡槽序号。
///
/// 卡槽按发牌顺序从左往右填，序号从 1 开始，因此「已持有的牌数（含本次新发的牌）」
/// 就是本次应填入的槽位序号。
pub fn slot_index_for(card_count: usize) -> u8 {
    card_count.min(MAX_HAND_CARDS) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::prelude::{point_of_rank, PokerSuiteEnum, SeatScore};
    use crate::MatchState;

    fn card(rank: i8) -> PokerCard {
        PokerCard::new(rank, PokerSuiteEnum::Spade)
    }

    fn refs(cards: &[PokerCard]) -> Vec<&PokerCard> {
        cards.iter().collect()
    }

    #[test]
    fn ranks_1_to_9_are_natural_points() {
        for rank in 1..=9 {
            assert_eq!(point_of_rank(rank), PokerReducedPoint::NaturalPoint(rank as u8));
        }
    }

    #[test]
    fn ten_and_face_cards_are_half_points() {
        for rank in [10, 11, 12, 13] {
            assert_eq!(point_of_rank(rank), PokerReducedPoint::HalfPoint);
        }
    }

    #[test]
    fn jokers_are_half_points() {
        assert_eq!(PokerCard::joker(true).point.point_type, PokerReducedPoint::HalfPoint);
        assert_eq!(PokerCard::joker(false).point.point_type, PokerReducedPoint::HalfPoint);
    }

    #[test]
    fn ten_counts_as_half_instead_of_ten() {
        let cards = vec![card(10), card(9)];
        assert_eq!(hand_point(&refs(&cards)), 9.5);
    }

    #[test]
    fn hand_point_sums_every_card() {
        let cards = vec![card(9), card(1), card(10)];
        // 9 + 1 + 0.5
        assert_eq!(hand_point(&refs(&cards)), 10.5);
    }

    #[test]
    fn hand_point_of_four_halves_and_a_five_is_seven() {
        let cards = vec![card(10), card(11), card(12), card(13), card(5)];
        // 0.5 * 4 + 5
        assert_eq!(hand_point(&refs(&cards)), 7.0);
    }

    #[test]
    fn sum_points_matches_hand_point() {
        let points = vec![PokerReducedPoint::NaturalPoint(9), PokerReducedPoint::HalfPoint];
        assert_eq!(sum_points(&points), 9.5);
    }

    #[test]
    fn bust_boundary_is_exclusive_at_ten_and_half() {
        assert!(!is_bust(9.5));
        assert!(!is_bust(10.0));
        assert!(!is_bust(10.5), "正好十点半不算爆点");
        assert!(is_bust(10.6));
        assert!(is_bust(11.0));
    }

    #[test]
    fn full_hand_boundary_is_five_cards() {
        assert!(!is_full(0));
        assert!(!is_full(4));
        assert!(is_full(5));
        assert!(is_full(6));
    }

    #[test]
    fn slot_index_counts_cards_from_one() {
        assert_eq!(slot_index_for(1), 1);
        assert_eq!(slot_index_for(2), 2);
        assert_eq!(slot_index_for(5), 5);
        assert_eq!(slot_index_for(6), 5, "超出上限时不应写入越界槽位");
    }

    fn score(point: f32, order: u64) -> SeatScore {
        SeatScore { point, card_count: 2, busted: is_bust(point), stop_order: order }
    }

    fn score_with(point: f32, card_count: usize, order: u64) -> SeatScore {
        SeatScore { point, card_count, busted: is_bust(point), stop_order: order }
    }

    #[test]
    fn higher_point_wins_when_neither_busts() {
        let small = score(3.0, 1);
        let big = score(7.5, 2);
        assert!(seat_beats(&big, &small, false, false), "点数大者赢");
        assert!(!seat_beats(&small, &big, false, false));
    }

    #[test]
    fn bust_loses_even_with_bigger_point() {
        let busted = SeatScore { point: 13.0, card_count: 5, busted: true, stop_order: 1 };
        let safe = score(9.0, 2);
        assert!(seat_beats(&safe, &busted, false, false), "爆点的一方直接输");
        assert!(!seat_beats(&busted, &safe, false, false));
    }

    #[test]
    fn more_cards_wins_when_points_are_equal() {
        let five = score_with(10.5, 5, 2);
        let two = score_with(10.5, 2, 1);
        assert!(seat_beats(&five, &two, false, false), "点数相同时牌多的人赢");
        assert!(!seat_beats(&two, &five, false, false));
    }

    #[test]
    fn dealer_wins_when_points_and_cards_are_equal() {
        let dealer = score(10.5, 2);
        let player = score(10.5, 1);
        assert!(seat_beats(&dealer, &player, true, false), "点数牌数都相同，庄家赢");
        assert!(!seat_beats(&player, &dealer, false, true));
    }

    #[test]
    fn first_to_reach_wins_when_neither_is_dealer() {
        let early = score(10.5, 1);
        let late = score(10.5, 2);
        assert!(seat_beats(&early, &late, false, false), "点数牌数都相同且都不是庄家，先到达者赢");
        assert!(!seat_beats(&late, &early, false, false));
    }

    #[test]
    fn both_busted_falls_back_to_dealer_then_order() {
        let dealer = SeatScore { point: 11.0, card_count: 5, busted: true, stop_order: 2 };
        let player = SeatScore { point: 13.0, card_count: 5, busted: true, stop_order: 1 };
        assert!(seat_beats(&dealer, &player, true, false), "双方都爆点时庄家赢");
        assert!(!seat_beats(&player, &dealer, false, true));
    }

    #[test]
    fn dealer_must_beat_every_other_seat() {
        let dealer = score(9.0, 1);
        let weaker = score(7.0, 2);
        let stronger = score(10.5, 3);
        assert_eq!(judge_match(&dealer, &[(MatchState::EastTurn, weaker)]), MatchWinner::Dealer);
        assert_eq!(
            judge_match(&dealer, &[(MatchState::EastTurn, weaker), (MatchState::NorthTurn, stronger)]),
            MatchWinner::Seat(MatchState::NorthTurn),
            "只要有闲家赢过庄家，就判该闲家胜"
        );
    }

    #[test]
    fn strongest_other_wins_when_several_beat_the_dealer() {
        let dealer = score(9.0, 1);
        let east = score(9.5, 2);
        let north = score(10.5, 3);
        // 东先停牌，但北点数更高；赢家必须是北，不能按停牌顺序取东
        assert_eq!(
            judge_match(&dealer, &[(MatchState::EastTurn, east), (MatchState::NorthTurn, north)]),
            MatchWinner::Seat(MatchState::NorthTurn),
            "多个闲家都赢庄家时，应取排名最靠前的一位"
        );
    }

    #[test]
    fn ranking_puts_higher_points_first() {
        let others = [
            (MatchState::EastTurn, SeatScore { point: 7.0, card_count: 2, busted: false, stop_order: 1 }),
            (MatchState::NorthTurn, SeatScore { point: 9.5, card_count: 2, busted: false, stop_order: 2 }),
            (MatchState::WestTurn, SeatScore { point: 3.0, card_count: 5, busted: true, stop_order: 3 }),
        ];
        let ranked = rank_others(&others);
        assert_eq!(ranked[0].0, MatchState::NorthTurn);
        assert_eq!(ranked[1].0, MatchState::EastTurn);
        assert_eq!(ranked[2].0, MatchState::WestTurn, "爆点者垫底");
    }

    #[test]
    fn ranking_prefers_more_cards_on_equal_points() {
        let others = [
            (MatchState::EastTurn, SeatScore { point: 10.5, card_count: 2, busted: false, stop_order: 1 }),
            (MatchState::NorthTurn, SeatScore { point: 10.5, card_count: 5, busted: false, stop_order: 2 }),
        ];
        let ranked = rank_others(&others);
        assert_eq!(ranked[0].0, MatchState::NorthTurn, "点数相同牌多者靠前");
    }

    #[test]
    fn half_point_cards_are_detected() {
        let cards = vec![card(9), card(10)];
        assert!(hand_has_half_point(&refs(&cards)));
        let cards = vec![card(9), card(3)];
        assert!(!hand_has_half_point(&refs(&cards)));
    }

    #[test]
    fn bean_deltas_settle_dealer_against_each_opponent() {
        // 庄家 9 点：赢过 3 点的东、输给 10.5 的北、赢过爆点的西
        let dealer = score(9.0, 1);
        let others = [
            (MatchState::EastTurn, score(3.0, 2)),
            (MatchState::NorthTurn, score(10.5, 3)),
            (MatchState::WestTurn, SeatScore { point: 11.5, card_count: 2, busted: true, stop_order: 4 }),
        ];
        let deltas = bean_deltas(MatchState::DealingSouth, &dealer, &others);

        // 南（庄家）：+10 -10 +10 = +10
        assert_eq!(deltas[0], 10, "庄家赢两家输一家，净 +10");
        assert_eq!(deltas[1], -10, "输给庄家的东家 -10");
        assert_eq!(deltas[2], 10, "赢下庄家的北家 +10");
        assert_eq!(deltas[3], -10, "爆点的西家 -10");
    }

    #[test]
    fn bean_deltas_transfer_zero_sum() {
        let dealer = score(9.0, 1);
        let others = [
            (MatchState::EastTurn, score(10.5, 2)),
            (MatchState::NorthTurn, score(10.0, 3)),
        ];
        let deltas = bean_deltas(MatchState::DealingSouth, &dealer, &others);
        assert_eq!(deltas.iter().sum::<i32>(), 0, "豆子只在玩家间转移，总和恒为 0");

        // 空位座位不参与结算
        assert_eq!(deltas[3], 0, "西家未参与，增量为 0");
    }

    #[test]
    fn bean_deltas_cover_busted_dealer_too() {
        // 庄家爆点、闲家也爆点：按平局处理，庄家优先 → 庄家赢
        let dealer = SeatScore { point: 12.0, card_count: 5, busted: true, stop_order: 2 };
        let other = SeatScore { point: 13.0, card_count: 5, busted: true, stop_order: 1 };
        let deltas = bean_deltas(MatchState::DealingSouth, &dealer, &[(MatchState::EastTurn, other)]);
        assert_eq!(deltas[0], ROUND_BET, "双方都爆点时庄家赢，仍按一注结算");
        assert_eq!(deltas[1], -ROUND_BET);
    }

    #[test]
    fn participating_seats_follow_opponent_count() {
        assert_eq!(participating_seats(1), [true, true, false, false], "1 个对手只有南、东");
        assert_eq!(participating_seats(2), [true, true, true, false], "2 个对手多一个北");
        assert_eq!(participating_seats(3), [true, true, true, true], "3 个对手四家全上");
    }

    #[test]
    fn next_dealer_walks_clockwise_and_skips_absent_seats() {
        let four = participating_seats(3);
        assert_eq!(next_dealer(MatchState::DealingSouth, &four), MatchState::EastTurn);
        assert_eq!(next_dealer(MatchState::EastTurn, &four), MatchState::NorthTurn);
        assert_eq!(next_dealer(MatchState::NorthTurn, &four), MatchState::WestTurn);
        assert_eq!(next_dealer(MatchState::WestTurn, &four), MatchState::DealingSouth, "西家之后绕回南家");

        let two = participating_seats(2);
        assert_eq!(next_dealer(MatchState::NorthTurn, &two), MatchState::DealingSouth, "北家之后回南家，跳过空位西");
        assert_eq!(next_dealer(MatchState::DealingSouth, &two), MatchState::EastTurn);

        let one = participating_seats(1);
        assert_eq!(next_dealer(MatchState::DealingSouth, &one), MatchState::EastTurn);
        assert_eq!(next_dealer(MatchState::EastTurn, &one), MatchState::DealingSouth, "1 个对手时只在南、东之间轮");
    }

    #[test]
    fn bean_deltas_follow_the_seat_that_actually_deals() {
        // 庄家换成东家：东 9 点，南 10.5 赢庄 → 东 −10、南 +10
        let dealer = score(9.0, 1);
        let deltas = bean_deltas(MatchState::EastTurn, &dealer, &[(MatchState::DealingSouth, score(10.5, 2))]);
        assert_eq!(deltas[0], ROUND_BET, "赢下庄家的南家 +10");
        assert_eq!(deltas[1], -ROUND_BET, "东家做庄输牌 −10");
        assert_eq!(deltas.iter().sum::<i32>(), 0);
    }
}
