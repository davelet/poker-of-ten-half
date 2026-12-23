//! P1 座位状态反馈（F1/F2/F3/F7/F13）与 F6 豆子飘字。
//!
//! 判定与渲染分离：`seat_view` 是纯函数，三个小系统各写互不重叠的组件，
//! 避免同一个系统里出现两个 `&mut BackgroundColor` 查询的借用一个冲突。

use bevy::prelude::*;

use crate::{
    components::prelude::*,
    constants::*,
    resources::prelude::*,
    rules::*,
    theme::*,
    HanTextStyle,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatStatus {
    Active,
    Stopped,
    Busted,
    Idle,
}

#[derive(Clone, Copy, Debug)]
pub struct SeatView {
    pub status: SeatStatus,
    pub point: f32,
    pub card_count: usize,
    pub stopped: bool,
    pub busted: bool,
}

/// 由当前状态、SkipTurn、PlayerFinish 与手牌数据推导某个座位的视觉状态。
///
/// `SkipTurn` 混用了「座位不存在」与「已停牌」两种语义，必须结合 `PlayerFinish`
/// 判断：空位开局就有 SkipTurn，但永远不会有 PlayerFinish，因此不会被标成「停」。
pub fn seat_view(
    seat: MatchState,
    match_state: MatchState,
    skip_query: &Query<&SkipTurn>,
    finish_query: &Query<&PlayerFinish>,
    hand_query: &Query<(&PokerCard, &PokerCardStatus)>,
) -> SeatView {
    let mut point = 0.0f32;
    let mut card_count = 0usize;
    for (card, status) in hand_query.iter() {
        if let PokerCardStatus::OnHand(owner) = *status {
            if owner == seat {
                point += card.point.point_type.point();
                card_count += 1;
            }
        }
    }
    let finish = finish_query.iter().find(|f| f.seat == seat);
    let stopped = skip_query.iter().any(|t| t.0 == seat) && finish.is_some();
    let busted = finish.map(|f| f.score.busted).unwrap_or(false) || is_bust(point);
    let active_seat = match match_state {
        MatchState::SouthTurn | MatchState::DealingSouth => Some(MatchState::DealingSouth),
        MatchState::EastTurn => Some(MatchState::EastTurn),
        MatchState::NorthTurn => Some(MatchState::NorthTurn),
        MatchState::WestTurn => Some(MatchState::WestTurn),
        _ => None,
    };
    let status = if busted {
        SeatStatus::Busted
    } else if stopped {
        SeatStatus::Stopped
    } else if active_seat == Some(seat) {
        SeatStatus::Active
    } else {
        SeatStatus::Idle
    };
    SeatView { status, point, card_count, stopped, busted }
}

/// 庄家轮转后刷新顶栏「庄：X」徽章
pub fn update_dealer_badge(dealer: Res<DealerSeat>, mut text_query: Query<&mut Text, With<DealerBadgeText>>) {
    if !dealer.is_changed() {
        return;
    }
    for mut text in &mut text_query {
        **text = format!("庄：{}", dealer_name(dealer.0));
    }
}

/// 庄家轮转后刷新座位名旁的「（庄）」标记
pub fn update_seat_name_tags(dealer: Res<DealerSeat>, mut text_query: Query<(&mut Text, &SeatNameText)>) {
    if !dealer.is_changed() {
        return;
    }
    for (mut text, seat) in &mut text_query {
        let tag = if seat.0 == dealer.0 { "（庄）" } else { "" };
        **text = format!("{}{}{}", PLAYER_PLOT_TEXT, seat.0.short_name(), tag);
    }
}

/// F1 呼吸高亮 + F2 爆点红框 + F3 停牌去描边降 alpha。
/// 呼吸动画由 `tick_ui_tweens` 写 `BorderColor`，本系统只负责按状态增删 UiTween。
pub fn update_seat_panel_status(
    match_state: Res<State<MatchState>>,
    skip_query: Query<&SkipTurn>,
    finish_query: Query<&PlayerFinish>,
    hand_query: Query<(&PokerCard, &PokerCardStatus)>,
    mut commands: Commands,
    mut panel_query: Query<(
        Entity,
        &mut Node,
        &mut BackgroundColor,
        &mut BorderColor,
        Option<&mut UiTween>,
        &SeatPanel,
    )>,
) {
    for (entity, mut node, mut bg, mut border, tween, panel) in &mut panel_query {
        let view = seat_view(panel.0, *match_state.get(), &skip_query, &finish_query, &hand_query);
        match view.status {
            SeatStatus::Active => {
                node.border = UiRect::all(px(2.0));
                bg.0 = PANEL_SEAT;
                if tween.is_none() {
                    commands.entity(entity).insert(UiTween::loop_forever(
                        BREATH_DURATION,
                        TweenKind::BorderPulse { base: ACCENT, peak: ACCENT_HOVER },
                    ));
                }
            },
            SeatStatus::Busted => {
                if tween.is_some() {
                    commands.entity(entity).remove::<UiTween>();
                }
                node.border = UiRect::all(px(2.0));
                *border = BorderColor::all(DANGER);
                bg.0 = PANEL_SEAT;
            },
            SeatStatus::Stopped => {
                if tween.is_some() {
                    commands.entity(entity).remove::<UiTween>();
                }
                node.border = UiRect::all(px(1.0));
                *border = BorderColor::all(Color::NONE);
                bg.0 = PANEL_SEAT_STOPPED;
            },
            SeatStatus::Idle => {
                if tween.is_some() {
                    commands.entity(entity).remove::<UiTween>();
                }
                node.border = UiRect::all(px(1.0));
                *border = BorderColor::all(Color::NONE);
                bg.0 = PANEL_SEAT;
            },
        }
    }
}

/// F1「行动中」/ F2「爆」/ F3「停」徽章
pub fn update_seat_badge_status(
    match_state: Res<State<MatchState>>,
    skip_query: Query<&SkipTurn>,
    finish_query: Query<&PlayerFinish>,
    hand_query: Query<(&PokerCard, &PokerCardStatus)>,
    mut badge_query: Query<(
        &mut Text,
        &mut TextColor,
        &mut BackgroundColor,
        &mut Node,
        &SeatBadgeRow,
    )>,
) {
    for (mut text, mut text_color, mut bg, mut node, badge) in &mut badge_query {
        let view = seat_view(badge.0, *match_state.get(), &skip_query, &finish_query, &hand_query);
        let (label, bg_color, fg_color) = match view.status {
            SeatStatus::Active => ("行动中", BADGE_ACTIVE_BG, TEXT_ON_LIGHT),
            SeatStatus::Busted => ("爆", BADGE_DANGER_BG, TEXT_ON_LIGHT),
            SeatStatus::Stopped => ("停", BADGE_MUTED_BG, TEXT_ON_DARK),
            SeatStatus::Idle => (BLANK_STRING, Color::NONE, TEXT_ON_LIGHT),
        };
        **text = label.to_string();
        bg.0 = bg_color;
        text_color.0 = fg_color;
        node.padding = if label.is_empty() {
            UiRect::default()
        } else {
            UiRect::axes(px(6.0), px(2.0))
        };
    }
}

/// F7 点数分档着色 + F13 对手手牌张数显示
pub fn update_seat_point_status(
    match_state: Res<State<MatchState>>,
    skip_query: Query<&SkipTurn>,
    finish_query: Query<&PlayerFinish>,
    hand_query: Query<(&PokerCard, &PokerCardStatus)>,
    mut point_query: Query<(&mut Text, &mut TextColor, &PlayerPointShown)>,
) {
    for (mut text, mut color, shown) in &mut point_query {
        let view = seat_view(shown.0, *match_state.get(), &skip_query, &finish_query, &hand_query);
        // F13：对手只显示点数与张数，不翻具体牌面
        **text = if shown.0 == MatchState::DealingSouth {
            view.point.to_string()
        } else {
            format!("{} · {}张", view.point, view.card_count)
        };
        color.0 = if view.busted {
            DANGER
        } else if view.point >= BUST_POINT - 0.5 {
            ACCENT
        } else if view.stopped {
            TEXT_MUTED
        } else {
            TEXT_ON_DARK
        };
    }
}

/// F6 豆子飘字：`SeatBeans` 变化后与 `LastBeans` 做差，生成 +10 / −10 上浮渐隐文本。
/// 实体挂在座位面板下做绝对定位，层级 2000 高于结算弹层遮罩（100）。
pub fn spawn_bean_floaters(
    beans: Res<SeatBeans>,
    mut last: ResMut<LastBeans>,
    mut commands: Commands,
    panel_query: Query<(Entity, &SeatPanel)>,
) {
    let old = last.0;
    for (idx, seat) in SEAT_ORDER.iter().enumerate() {
        let delta = beans.beans[idx] - old.beans[idx];
        if delta == 0 {
            continue;
        }
        let Some((panel_entity, _)) = panel_query.iter().find(|(_, panel)| panel.0 == *seat) else {
            continue;
        };
        let color = if delta > 0 { SUCCESS } else { DANGER };
        commands.entity(panel_entity).with_children(|parent| {
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(0.0),
                    right: px(8.0),
                    ..default()
                },
                GlobalZIndex(2000),
                UiTransform::IDENTITY,
                HanTextStyle::default()
                    .with_color(color)
                    .with_font_size(FONT_BODY)
                    .text(format!("{delta:+}")),
                FloatingBean(*seat),
                UiTween::once_despawn(
                    FLOAT_BEAN_DURATION,
                    TweenKind::FloatUp { from_y: 0.0, to_y: -36.0 },
                ),
            ));
        });
    }
    last.0 = *beans;
}
