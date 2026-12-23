//! 弹层系统（F5 结算弹层 / F8 退出确认）与键盘输入屏蔽。
//!
//! 采用自绘遮罩 + 居中卡片 + `GlobalZIndex`，不使用 `ModalDialog`：
//! 它的焦点陷阱与本项目直接轮询 `ButtonInput` 的输入模型冲突，且 Esc 依赖焦点
//! 落在 barrier 上不可靠；统一由 `UiModalOpen` 管理输入守卫与层级。

use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::{
    components::prelude::*,
    resources::prelude::*,
    rules::*,
    theme::*,
    HanTextStyle, MatchState,
};

/// 结算弹层逐行数据展示（只显示点数/张数/胜负/豆变动，不翻牌面）
pub fn show_result_modal(
    outcome: Res<MatchOutcome>,
    mut modal: ResMut<UiModalOpen>,
    mut commands: Commands,
    existing: Query<Entity, With<ModalRoot>>,
) {
    if !modal.is_changed() && !outcome.is_changed() {
        return;
    }
    if outcome.seats.is_empty() || *modal == UiModalOpen::ExitConfirm {
        return;
    }
    if *modal == UiModalOpen::Result {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let head = match outcome.winner {
        Some(MatchWinner::Dealer) => "庄家（你）胜".to_string(),
        Some(MatchWinner::Seat(seat)) => format!("{}胜", seat.short_name()),
        None => "本轮结束".to_string(),
    };

    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(SCRIM),
            GlobalZIndex(100),
            ModalRoot,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: px(RESULT_MODAL_WIDTH),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        padding: UiRect::all(px(24.0)),
                        row_gap: px(10.0),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(12.0)),
                        ..default()
                    },
                    BorderColor::all(BORDER_ON_CARD),
                    BackgroundColor(CARD_FACE),
                    GlobalZIndex(101),
                    UiTransform::IDENTITY,
                    UiTween::once(
                        MODAL_POP_DURATION,
                        TweenKind::ScaleIn { from: 0.85, to: 1.0 },
                    ),
                ))
                .with_children(|parent| {
                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_ON_LIGHT)
                            .with_font_size(FONT_H1)
                            .text("本轮结算"),
                    );
                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_ON_LIGHT)
                            .with_font_size(FONT_BODY)
                            .text(head),
                    );

                    // 逐家结果行
                    for result in &outcome.seats {
                        spawn_result_row(parent, *result);
                    }

                    parent
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            column_gap: px(20.0),
                            margin: UiRect::top(px(10.0)),
                            ..default()
                        })
                        .with_children(|parent| {
                            spawn_modal_button(parent, "再来一轮", ModalAction::Restart, ThemeButtonKind::Primary);
                            spawn_modal_button(parent, "返回菜单", ModalAction::BackToMenu, ThemeButtonKind::Secondary);
                        });

                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_ON_LIGHT)
                            .with_font_size(FONT_SUB)
                            .text("R 再来一轮 · B 返回菜单"),
                    );
                });
        });

    *modal = UiModalOpen::Result;
}

fn spawn_result_row(parent: &mut ChildSpawnerCommands, result: SeatResult) {
    let name = match result.seat {
        MatchState::DealingSouth => "南（庄）".to_string(),
        MatchState::EastTurn => "东".to_string(),
        MatchState::NorthTurn => "北".to_string(),
        MatchState::WestTurn => "西".to_string(),
        _ => "?".to_string(),
    };
    let score = if result.busted {
        format!("{}点 爆点 · {}张", result.point, result.card_count)
    } else {
        format!("{}点 · {}张", result.point, result.card_count)
    };
    let (verdict, verdict_color) = if result.is_winner {
        ("胜", SUCCESS_ON_LIGHT)
    } else if result.delta < 0 {
        ("负", DANGER_ON_LIGHT)
    } else {
        ("平", TEXT_ON_LIGHT)
    };
    let delta_color = if result.delta > 0 {
        SUCCESS_ON_LIGHT
    } else if result.delta < 0 {
        DANGER_ON_LIGHT
    } else {
        TEXT_ON_LIGHT
    };
    let delta_text = if result.delta == 0 {
        "豆±0".to_string()
    } else {
        format!("豆{:+}", result.delta)
    };

    parent
        .spawn(Node {
            width: percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(10.0), px(6.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(6.0)),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn(
                HanTextStyle::default()
                    .with_color(TEXT_ON_LIGHT)
                    .with_font_size(FONT_BODY)
                    .text(name),
            );
            parent.spawn(
                HanTextStyle::default()
                    .with_color(TEXT_ON_LIGHT)
                    .with_font_size(FONT_SUB)
                    .text(score),
            );
            parent.spawn(
                HanTextStyle::default()
                    .with_color(verdict_color)
                    .with_font_size(FONT_BODY)
                    .text(verdict),
            );
            parent.spawn(
                HanTextStyle::default()
                    .with_color(delta_color)
                    .with_font_size(FONT_BODY)
                    .text(delta_text),
            );
        });
}

/// 弹层按钮动作
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalAction {
    Restart,
    BackToMenu,
    ConfirmExit,
    Cancel,
}

fn spawn_modal_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: ModalAction,
    kind: ThemeButtonKind,
) {
    let colors = button_colors(kind);
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: px(180.0),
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
            action,
        ))
        .with_children(|parent| {
            parent.spawn(
                HanTextStyle::default()
                    .with_color(button_text_color(kind, false))
                    .with_font_size(FONT_BODY)
                    .text(label),
            );
        });
}

/// F8 退出确认弹层：由 `UiModalOpen::ExitConfirm` 驱动
pub fn show_exit_confirm_modal(
    modal: Res<UiModalOpen>,
    mut commands: Commands,
    existing: Query<Entity, With<ModalRoot>>,
) {
    if !modal.is_changed() {
        return;
    }
    if *modal != UiModalOpen::ExitConfirm {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(SCRIM),
            GlobalZIndex(100),
            ModalRoot,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: px(420.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(px(28.0)),
                        row_gap: px(16.0),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(12.0)),
                        ..default()
                    },
                    BorderColor::all(BORDER_ON_CARD),
                    BackgroundColor(CARD_FACE),
                    GlobalZIndex(101),
                    UiTransform::IDENTITY,
                    UiTween::once(
                        MODAL_POP_DURATION,
                        TweenKind::ScaleIn { from: 0.85, to: 1.0 },
                    ),
                ))
                .with_children(|parent| {
                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_ON_LIGHT)
                            .with_font_size(FONT_H1)
                            .text("确认退出？"),
                    );
                    parent
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(20.0),
                            ..default()
                        })
                        .with_children(|parent| {
                            spawn_modal_button(parent, "确认退出", ModalAction::ConfirmExit, ThemeButtonKind::Primary);
                            spawn_modal_button(parent, "取消", ModalAction::Cancel, ThemeButtonKind::Secondary);
                        });
                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_ON_LIGHT)
                            .with_font_size(FONT_SUB)
                            .text("按 Esc 取消"),
                    );
                });
        });
}

/// 关闭弹层时销毁全部 ModalRoot
pub fn despawn_modal_when_closed(
    modal: Res<UiModalOpen>,
    mut commands: Commands,
    existing: Query<Entity, With<ModalRoot>>,
) {
    if *modal == UiModalOpen::None && modal.is_changed() {
        for entity in &existing {
            commands.entity(entity).despawn();
        }
    }
}

/// 离开菜单/对局时兜底清理弹层与模态状态
pub fn cleanup_modal(
    mut commands: Commands,
    mut modal: ResMut<UiModalOpen>,
    existing: Query<Entity, With<ModalRoot>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    *modal = UiModalOpen::None;
}

/// Esc 取消退出确认
pub fn cancel_modal_with_esc(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut modal: ResMut<UiModalOpen>,
) {
    if *modal == UiModalOpen::ExitConfirm && keyboard_input.just_pressed(KeyCode::Escape) {
        *modal = UiModalOpen::None;
    }
}

/// 弹层按钮点击 → 退出 / 取消 / 重开 / 返回菜单
pub fn modal_button_clicks(
    query: Query<(&ModalAction, &bevy::ui::Pressed), Added<bevy::ui::Pressed>>,
    mut modal: ResMut<UiModalOpen>,
    mut app_exit: MessageWriter<AppExit>,
    mut game_state: ResMut<NextState<MatchState>>,
    mut app_state: ResMut<NextState<crate::AppState>>,
    current_app: Res<State<crate::AppState>>,
) {
    for (action, _pressed) in &query {
        match action {
            ModalAction::ConfirmExit => {
                app_exit.write(AppExit::Success);
            },
            ModalAction::Cancel => {
                *modal = UiModalOpen::None;
            },
            ModalAction::Restart => {
                *modal = UiModalOpen::None;
                if *current_app.get() == crate::AppState::Game {
                    game_state.set_if_different(MatchState::Idle);
                }
            },
            ModalAction::BackToMenu => {
                *modal = UiModalOpen::None;
                app_state.set(crate::AppState::Menu);
            },
        }
    }
}
