use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::{components::prelude::*, constants::*, resources::MatchPlayerCount, theme::*, HanTextStyle, MatchState};

use crate::rules::INITIAL_BEANS;

/// 卡槽外框：发牌/重开时切换「空槽低对比」与「白底卡面」两种样式
#[derive(Component, Debug, Clone, Copy)]
pub struct CardSlotFrame(pub MatchState, pub u8);

pub fn place_stage(
    parent: &mut ChildSpawnerCommands,
    player_count: &MatchPlayerCount,
    card_images: &CardImageAssets,
    dealer: MatchState,
) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(FELT),
        ))
        .with_children(|parent| {
            // 可平铺毡面暗纹（P2 资产，低透明度，作为最底层子节点）
            if let Some(felt) = &card_images.felt {
                parent.spawn((
                    ImageNode {
                        image: felt.clone(),
                        color: Color::srgba(1.0, 1.0, 1.0, 0.28),
                        image_mode: NodeImageMode::Tiled {
                            tile_x: true,
                            tile_y: true,
                            stretch_value: 1.0,
                        },
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                ));
            }
            // 三行：北 32% / 中 36% / 南 32%，与 3.6 尺寸预算一致
            place_north_line(parent, dealer);
            place_center_line(parent, player_count, dealer);
            place_south_line(parent, dealer);
        });
}

pub fn place_bottom_bar(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                height: px(BOTTOM_BAR_HEIGHT),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(6.0),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|parent| {
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(20.0),
                    ..default()
                })
                .with_children(|parent| {
                    spawn_game_button(parent, DEAL_POKER_BUTTON_TEXT, 180.0, ButtonOnGamePage::DealPokerButton, ThemeButtonKind::Primary);
                    spawn_game_button(parent, STOP_DEALING_BUTTON_TEXT, 180.0, ButtonOnGamePage::StopDealingButton, ThemeButtonKind::Secondary);
                });

            parent.spawn(
                HanTextStyle::default()
                    .with_color(TEXT_MUTED)
                    .with_font_size(FONT_SUB)
                    .text(GAME_SHORTCUTS_TEXT),
            );
        });
}

fn place_north_line(parent: &mut ChildSpawnerCommands, dealer: MatchState) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: percent(32.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            spawn_player(parent, FlexDirection::Column, MatchState::NorthTurn, true, dealer);
        });
}

// 中间的包括左边、中桌、右边
fn place_center_line(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount, dealer: MatchState) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: percent(36.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            // 西方玩家：只有在3个对手时才显示
            let has_west = matches!(player_count, MatchPlayerCount::Three);
            spawn_player(parent, FlexDirection::Column, MatchState::WestTurn, has_west, dealer);

            setup_deck_stage(parent);

            // 东方玩家：在2个或3个对手时显示
            let has_east = matches!(player_count, MatchPlayerCount::Two | MatchPlayerCount::Three);
            spawn_player(parent, FlexDirection::Column, MatchState::EastTurn, has_east, dealer);
        });
}

// 中间牌桌：未发的和已弃的
fn setup_deck_stage(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: percent(40.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(12.0),
                border_radius: BorderRadius::all(px(SEAT_RADIUS)),
                ..default()
            },
            BackgroundColor(PANEL_SEAT),
        ))
        .with_children(|parent| {
            spawn_deck_box(parent, POKER_DECK_AVAILABLE_TEXT, 150.0, 62.0, DeckArea::AVAIL);
            spawn_deck_box(parent, POKER_USED_TEXT, 130.0, 52.0, DeckArea::USED);

            // 结算结果：每轮结束后由 match_ended 写入（P1 改为弹层）
            parent.spawn((
                HanTextStyle::default().with_color(TEXT_ON_DARK).with_font_size(FONT_BODY).text(BLANK_STRING),
                MatchResultShown,
            ));
        });
}

/// 牌堆/弃牌堆：标签 `sub 16` 与数字 `h1 28` 拆成两个节点
fn spawn_deck_box(parent: &mut ChildSpawnerCommands, label: &str, width: f32, height: f32, area: DeckArea) {
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(8.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(CARD_RADIUS)),
                ..default()
            },
            BorderColor::all(BORDER_ON_CARD),
            BackgroundColor(CARD_FACE),
        ))
        .with_children(|parent| {
            parent.spawn(
                HanTextStyle::default()
                    .with_color(TEXT_ON_LIGHT)
                    .with_font_size(FONT_SUB)
                    .text(label),
            );
            parent.spawn((
                HanTextStyle::default()
                    .with_color(TEXT_ON_LIGHT)
                    .with_font_size(FONT_H1)
                    .text(BLANK_STRING),
                area,
            ));
        });
}

fn place_south_line(parent: &mut ChildSpawnerCommands, dealer: MatchState) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: percent(32.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            spawn_player(parent, FlexDirection::Column, MatchState::DealingSouth, true, dealer);
        });
}

fn spawn_player(
    parent: &mut ChildSpawnerCommands,
    flex_direction: FlexDirection,
    turn: MatchState,
    has_content: bool,
    dealer: MatchState,
) {
    let side_position = matches!(turn, MatchState::EastTurn | MatchState::WestTurn);
    let card_w = if side_position { CARD_W_EW } else { CARD_W_NS };
    let card_h = if side_position { CARD_H_EW } else { CARD_H_NS };

    parent
        .spawn((
            Node {
                width: percent(if side_position { 30.0 } else { 40.0 }),
                height: percent(100.0),
                flex_direction,
                align_items: AlignItems::Stretch,
                padding: UiRect::all(px(SEAT_PADDING)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(SEAT_RADIUS)),
                ..default()
            },
            BorderColor::all(if has_content { Color::NONE } else { BORDER_ON_DARK }),
            BackgroundColor(PANEL_SEAT),
            SeatPanel(turn),
        ))
        .with_children(|parent| {
            // 固定信息行 28px
            parent
                .spawn(Node {
                    height: px(SEAT_INFO_ROW_HEIGHT),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|parent| {
                    if has_content {
                        let dealer_tag = if turn == dealer { "（庄）" } else { "" };
                        parent.spawn((
                            HanTextStyle::default()
                                .with_color(TEXT_ON_DARK)
                                .with_font_size(FONT_BODY)
                                .text(format!("{}{}{}", PLAYER_PLOT_TEXT, generate_player_name(&turn), dealer_tag)),
                            SeatNameText(turn),
                        ));
                        // 状态徽章（行动中 / 爆 / 停）：由 `update_seat_status` 按局势切换
                        parent.spawn((
                            Node {
                                border_radius: BorderRadius::all(px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            HanTextStyle::default()
                                .with_color(TEXT_ON_LIGHT)
                                .with_font_size(FONT_SUB)
                                .text(BLANK_STRING),
                            SeatBadgeRow(turn),
                        ));
                        // 豆子数值由 `SeatBeans` 资源驱动，这里只写初始值；
                        // 结算后 `show_seat_beans` 会刷新这张文本
                        parent.spawn((
                            HanTextStyle::default()
                                .with_color(TEXT_MUTED)
                                .with_font_size(FONT_SUB)
                                .text(format!("{}{}", PLAYER_BEANS_TEXT, INITIAL_BEANS)),
                            PlayerCoinShown(turn),
                        ));
                    }
                });

            // 卡区 flex_grow：5 个卡槽
            parent
                .spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(CARD_GAP),
                    ..default()
                })
                .with_children(|parent| {
                    // 不存在的座位（F9）：保留低对比空框，不渲染卡槽内容
                    if has_content {
                        for idx in 1..=5u8 {
                            spawn_card_slot(parent, turn, idx, card_w, card_h);
                        }
                    }
                });

            // 固定点数行 30px
            parent
                .spawn(Node {
                    height: px(SEAT_POINT_ROW_HEIGHT),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(4.0),
                    ..default()
                })
                .with_children(|parent| {
                    if has_content {
                        parent.spawn(
                            HanTextStyle::default()
                                .with_color(TEXT_MUTED)
                                .with_font_size(FONT_SUB)
                                .text(TOTAL_POINT_TEXT),
                        );
                        parent.spawn((
                            HanTextStyle::default()
                                .with_color(TEXT_ON_DARK)
                                .with_font_size(FONT_BODY)
                                .text(BLANK_STRING),
                            PlayerPointShown(turn),
                        ));
                    }
                });
        });
}

fn spawn_card_slot(parent: &mut ChildSpawnerCommands, turn: MatchState, idx: u8, card_w: f32, card_h: f32) {
    parent
        .spawn((
            Node {
                width: px(card_w),
                height: px(card_h),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(4.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(CARD_RADIUS)),
                ..default()
            },
            BorderColor::all(BORDER_ON_DARK),
            BackgroundColor(Color::NONE),
            UiTransform::IDENTITY,
            CardSlotFrame(turn, idx),
        ))
        .with_children(|parent| {
            // P2 图片牌面 / 卡背：默认透明，发牌时按 CardImageAssets 写入
            parent.spawn((
                ImageNode {
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                CardSlotImage(turn, idx),
            ));
            parent.spawn((
                HanTextStyle::default()
                    .with_color(TEXT_MUTED)
                    .with_font_size(FONT_SUB)
                    .text(POKER_EMPTY_SLOT_TEXT),
                PokerCardTypeSlotWithIndex(idx),
                SinglePokerAreaSlot(turn),
            ));
            parent.spawn((
                HanTextStyle::default()
                    .with_color(TEXT_ON_LIGHT)
                    .with_font_size(FONT_H1)
                    .text(BLANK_STRING),
                PokerCardRankSlotWithIndex(idx),
                SinglePokerAreaSlot(turn),
            ));
        });
}

fn generate_player_name(turn: &MatchState) -> String {
    match *turn {
        MatchState::DealingSouth => "南".to_string(),
        MatchState::WestTurn => "西".to_string(),
        MatchState::NorthTurn => "北".to_string(),
        MatchState::EastTurn => "东".to_string(),
        _ => panic!("Invalid turn"),
    }
}

fn spawn_game_button(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    width: f32,
    tag: ButtonOnGamePage,
    kind: ThemeButtonKind,
) {
    let colors = button_colors(kind);
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: px(width),
                height: px(BUTTON_HEIGHT),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
                ..default()
            },
            BorderColor::all(if kind == ThemeButtonKind::Secondary { BORDER_ON_DARK } else { Color::NONE }),
            BackgroundColor(colors.normal),
            colors,
            kind,
            tag,
        ))
        .with_children(|parent| {
            parent.spawn(
                HanTextStyle::default()
                    .with_color(button_text_color(kind, false))
                    .with_font_size(FONT_BODY)
                    .text(text),
            );
        });
}
