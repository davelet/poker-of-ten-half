use bevy::picking::hover::Hovered;
use bevy::ui_widgets::Button;
use bevy::{color::palettes::css::*, prelude::*};

use crate::{components::prelude::*, constants::*, resources::prelude::MatchPlayerCount, HanTextStyle};

pub fn place_header(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount) {
    let style = HanTextStyle::default().with_color(Color::Srgba(BLACK)).with_font_size(30.0);
    parent
        .spawn((
            Node { align_items: AlignItems::Center, width: percent(100.0), ..default() },
            BackgroundColor(Color::Srgba(DARK_ORANGE)),
        ))
        .with_children(|parent| {
            spawn_header_button(
                parent,
                RETURN_TO_MENU_BUTTON_TEXT,
                &style,
                ButtonOnGamePage::BackMenuButton,
                ButtonColors::new(Color::Srgba(LIGHT_BLUE), Color::Srgba(DARK_BLUE), Color::Srgba(DARK_BLUE)),
            );

            parent
                .spawn((
                    Node { width: percent(60.0), align_items: AlignItems::Center, flex_direction: FlexDirection::Column, ..default() },
                    BackgroundColor(Color::Srgba(YELLOW)),
                ))
                .with_children(|parent| {
                    // 庄家就是玩家自己（南家），明确告诉玩家他享有平局判胜的优势
                    parent.spawn(style.text(format!("{} · 你是庄家，平局算你赢", player_count.as_str())));
                });

            spawn_header_button(
                parent,
                EXIT_BUTTON_TEXT,
                &style,
                ButtonOnGamePage::ExitGameButton,
                ButtonColors::new(Color::Srgba(LIGHT_GRAY), Color::Srgba(DARK_GREY), Color::Srgba(DARK_GREY)),
            );
        });
}

fn spawn_header_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    style: &HanTextStyle,
    tag: ButtonOnGamePage,
    colors: ButtonColors,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: percent(20.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(colors.normal),
            colors,
            tag,
        ))
        .with_children(|parent| {
            parent.spawn(style.text(label));
        });
}
