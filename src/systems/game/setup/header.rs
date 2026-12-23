use bevy::picking::hover::Hovered;
use bevy::ui_widgets::Button;
use bevy::prelude::*;

use crate::{
    components::prelude::*, constants::*, resources::prelude::MatchPlayerCount, rules::dealer_name, theme::*, HanTextStyle,
    MatchState,
};

pub fn place_header(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount, dealer: MatchState) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                height: px(HEADER_HEIGHT),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::horizontal(px(12.0)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|parent| {
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(8.0),
                    ..default()
                })
                .with_children(|parent| {
                    spawn_header_button(parent, RETURN_TO_MENU_BUTTON_TEXT, ButtonOnGamePage::BackMenuButton);
                    spawn_header_button(parent, RENEW_GAME_BUTTON_TEXT, ButtonOnGamePage::RenewGameButton);
                });

            // 单行信息 + 金色「庄」徽章，替代原来的黄色大横条
            parent
                .spawn(Node {
                    height: percent(100.0),
                    flex_grow: 1.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Row,
                    column_gap: px(8.0),
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_ON_DARK)
                            .with_font_size(FONT_BODY)
                            .text(format!("{} ·", player_count.as_str())),
                    );
                    parent
                        .spawn((
                            Node {
                                padding: UiRect::axes(px(8.0), px(2.0)),
                                border_radius: BorderRadius::all(px(6.0)),
                                ..default()
                            },
                            BackgroundColor(ACCENT),
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                HanTextStyle::default()
                                    .with_color(TEXT_ON_LIGHT)
                                    .with_font_size(FONT_SUB)
                                    .text(format!("庄：{}", dealer_name(dealer))),
                                DealerBadgeText,
                            ));
                        });
                    parent.spawn(
                        HanTextStyle::default()
                            .with_color(TEXT_MUTED)
                            .with_font_size(FONT_SUB)
                            .text("平局算庄家赢"),
                    );
                });

            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(8.0),
                    ..default()
                })
                .with_children(|parent| {
                    spawn_volume_button(parent);
                    spawn_header_button(parent, EXIT_BUTTON_TEXT, ButtonOnGamePage::ExitGameButton);
                });
        });
}

/// 音量开关（P2 音效）：点击切换 `SoundEnabled` / `GlobalVolume`
fn spawn_volume_button(parent: &mut ChildSpawnerCommands) {
    let kind = ThemeButtonKind::Secondary;
    let colors = button_colors(kind);
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: px(100.0),
                height: px(BUTTON_HEIGHT),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
                ..default()
            },
            BorderColor::all(BORDER_ON_DARK),
            BackgroundColor(colors.normal),
            colors,
            kind,
            VolumeToggleButton,
        ))
        .with_children(|parent| {
            parent.spawn(
                HanTextStyle::default()
                    .with_color(button_text_color(kind, false))
                    .with_font_size(FONT_SUB)
                    .text(VOLUME_ON_TEXT),
            );
        });
}

fn spawn_header_button(parent: &mut ChildSpawnerCommands, label: &str, tag: ButtonOnGamePage) {
    let kind = ThemeButtonKind::Secondary;
    let colors = button_colors(kind);
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: px(140.0),
                height: px(BUTTON_HEIGHT),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
                ..default()
            },
            BorderColor::all(BORDER_ON_DARK),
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
                    .text(label),
            );
        });
}
