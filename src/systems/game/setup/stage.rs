use bevy::picking::hover::Hovered;
use bevy::ui_widgets::Button;
use bevy::{color::palettes::css::*, prelude::*};

use crate::{components::prelude::*, constants::*, resources::MatchPlayerCount, HanTextStyle, MatchState};

use crate::rules::INITIAL_BEANS;

pub fn place_stage(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                flex_grow: 1.0,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::Srgba(LIGHT_CYAN)),
        ))
        .with_children(|parent| {
            // 三行布局：对面、中、自己。其中中间的包括左边、中桌、右边
            place_north_line(parent);
            place_center_line(parent, player_count);
            place_south_line(parent);
        });
}

fn place_north_line(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: percent(30.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|parent| {
            spawn_player(parent, MEDIUM_PURPLE, FlexDirection::Column, MatchState::NorthTurn, true);
        });
}

// 中间的包括左边、中桌、右边
fn place_center_line(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: percent(40.0),
            align_items: AlignItems::Center,
            margin: UiRect::all(px(10.0)),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            // 西方玩家：只有在3个对手时才显示
            let has_west = matches!(player_count, MatchPlayerCount::Three);
            spawn_player(parent, GREEN_YELLOW, FlexDirection::ColumnReverse, MatchState::WestTurn, has_west);

            setup_deck_stage(parent);

            // 东方玩家：在2个或3个对手时显示
            let has_east = matches!(player_count, MatchPlayerCount::Two | MatchPlayerCount::Three);
            spawn_player(parent, PINK, FlexDirection::ColumnReverse, MatchState::EastTurn, has_east);
        });
}

// 中间拍桌，未发的和已弃的
fn setup_deck_stage(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: percent(40.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin: UiRect::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::Srgba(WHITE)),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: percent(90.0),
                        height: percent(36.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::all(px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::Srgba(LIGHT_SEA_GREEN)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        HanTextStyle::default().with_color(Color::BLACK).with_font_size(48.0).text(POKER_DECK_AVAILABLE_TEXT),
                        DeckArea::AVAIL,
                    ));
                });

            parent
                .spawn((
                    Node {
                        width: percent(70.0),
                        height: percent(36.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::all(px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::Srgba(LIGHT_SKY_BLUE)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        HanTextStyle::default().with_color(Color::BLACK).with_font_size(26.0).text(POKER_USED_TEXT),
                        DeckArea::USED,
                    ));
                });

            // 结算结果：每轮结束后由 match_ended 写入
            parent.spawn((
                HanTextStyle::default().with_color(Color::BLACK).with_font_size(16.0).text(BLANK_STRING),
                MatchResultShown,
            ));
        });
}

fn place_south_line(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: percent(30.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            let style = HanTextStyle::default().with_color(Color::BLACK).with_font_size(26.0);
            spawn_game_button(
                parent,
                FlexDirection::RowReverse,
                &style,
                RENEW_GAME_BUTTON_TEXT,
                ButtonOnGamePage::RenewGameButton,
                28.0,
            );

            spawn_player(parent, LIGHT_CORAL, FlexDirection::ColumnReverse, MatchState::DealingSouth, true);

            parent
                .spawn(Node {
                    width: percent(32.0),
                    height: percent(100.0),
                    flex_direction: FlexDirection::ColumnReverse,
                    margin: UiRect::all(px(8.0)),
                    ..default()
                })
                .with_children(|parent| {
                    spawn_game_button(parent, FlexDirection::Row, &style, DEAL_POKER_BUTTON_TEXT, ButtonOnGamePage::DealPokerButton, 100.0);
                    spawn_game_button(parent, FlexDirection::Row, &style, STOP_DEALING_BUTTON_TEXT, ButtonOnGamePage::StopDealingButton, 100.0);
                });
        });
}

fn spawn_player(
    parent: &mut ChildSpawnerCommands,
    bg_color: Srgba,
    flex_direction: FlexDirection,
    turn: MatchState,
    has_content: bool,
) {
    let side_position = turn == MatchState::EastTurn || turn == MatchState::WestTurn;
    parent
        .spawn((
            Node {
                width: percent(if side_position { 30.0 } else { 40.0 }),
                height: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction,
                ..default()
            },
            BackgroundColor(Color::Srgba(bg_color)),
        ))
        .with_children(|parent| {
            let style = HanTextStyle::default().with_color(Color::BLACK).with_font_size(20.0);
            if has_content {
                // 庄家就是玩家自己（南家），界面上要标出来
                let dealer_tag = if turn == MatchState::DealingSouth { "（庄家）" } else { "" };
                parent.spawn(
                    style
                        .clone()
                        .text(format!("{}{}{}", PLAYER_PLOT_TEXT, generate_player_name(&turn), dealer_tag)),
                );
                // 豆子数值由 `SeatBeans` 资源驱动，这里只写初始值；
                // 结算后 `show_seat_beans` 会刷新这张文本
                parent.spawn((
                    style.clone().text(format!("{}{}", PLAYER_BEANS_TEXT, INITIAL_BEANS)),
                    PlayerCoinShown(turn),
                ));
                spawn_cards(parent, &turn);
            } else {
                parent.spawn(style.text("Nobody"));
            }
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
    flex_direction: FlexDirection,
    style: &HanTextStyle,
    text: &str,
    button_on_game_page: ButtonOnGamePage,
    width_pct: f32,
) {
    parent
        .spawn(Node { width: percent(width_pct), flex_direction, margin: UiRect::all(px(8.0)), ..default() })
        .with_children(|parent| {
            parent
                .spawn(Node { height: percent(100.0), flex_direction: FlexDirection::ColumnReverse, ..default() })
                .with_children(|parent| {
                    parent
                        .spawn((
                            Button,
                            Hovered::default(),
                            Node::default(),
                            BackgroundColor(Color::NONE),
                            ButtonColors::new(
                                Color::NONE,
                                Color::Srgba(LIGHT_SEA_GREEN),
                                Color::Srgba(DARK_SEA_GREEN),
                            ),
                            button_on_game_page,
                        ))
                        .with_children(|parent| {
                            parent.spawn(style.text(text));
                        });
                });
        });
}

fn spawn_cards(parent: &mut ChildSpawnerCommands, turn: &MatchState) {
    let style = HanTextStyle::default().with_color(Color::BLACK).with_font_size(26.0);
    parent
        .spawn((
            Node { width: percent(80.0), height: percent(50.0), ..default() },
            BackgroundColor(Color::Srgba(WHITE)),
        ))
        .with_children(|parent| {
            for idx in 1..=5u8 {
                parent
                    .spawn((
                        Node {
                            width: percent(20.0),
                            margin: UiRect::all(percent(4.0)),
                            flex_direction: FlexDirection::Column,
                            border: UiRect::all(px(1.0)),
                            ..default()
                        },
                        BorderColor::all(Color::Srgba(BLACK)),
                        BackgroundColor(Color::Srgba(DARK_OLIVEGREEN)),
                    ))
                    .with_children(|parent| {
                        parent
                            .spawn(Node::default())
                            .with_children(|parent| {
                                parent.spawn((
                                    style.text(POKER_EMPTY_SLOT_TEXT),
                                    PokerCardTypeSlotWithIndex(idx),
                                    SinglePokerAreaSlot(*turn),
                                ));
                                parent.spawn((
                                    style.text(BLANK_STRING),
                                    PokerCardRankSlotWithIndex(idx),
                                    SinglePokerAreaSlot(*turn),
                                ));
                            });
                    });
            }
        });
    parent
        .spawn((
            Node { width: percent(80.0), height: percent(30.0), align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::Srgba(LIGHT_CYAN)),
        ))
        .with_children(|parent| {
            parent
                .spawn(Node { width: percent(60.0), margin: UiRect::horizontal(percent(25.0)), ..default() })
                .with_children(|parent| {
                    let style = style.clone().with_font_size(30.0);
                    parent.spawn(style.text(TOTAL_POINT_TEXT));
                    parent.spawn((style.text(BLANK_STRING), PlayerPointShown(*turn)));
                });
        });
}
