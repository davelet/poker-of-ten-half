use bevy::picking::hover::Hovered;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;
use bevy::{color::palettes::css::*, prelude::*};

use crate::{components::prelude::*, constants::*, resources::prelude::*, AppState};

pub fn show_menu(mut commands: Commands, player_count: Res<MatchPlayerCount>) {
    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            OnMenuScreen,
        ))
        .with_children(|parent| {
            place_title(parent);

            place_image(parent);

            place_buttons(parent, &player_count);
        });
}

/// 菜单里的一颗按钮：统一的尺寸、三态配色与标签组件。
fn spawn_menu_button(
    parent: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    font_size: f32,
    tag: ButtonOnMenuPage,
    colors: ButtonColors,
    margin: UiRect,
) {
    let style = HanTextStyle::default().with_color(TEXT_COLOR).with_font_size(font_size);
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: px(220.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin,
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

fn place_buttons(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            margin: UiRect::all(px(12.0)),
            ..default()
        })
        .with_children(|p| {
            // 第一行：玩家数量选择
            spawn_menu_button(
                p,
                format!("对手数量: {}(P)", player_count.count()),
                26.0,
                ButtonOnMenuPage::PlayerCountButton,
                ButtonColors::new(Color::Srgba(DARK_GREY), START_BUTTON_HOVER_COLOR.0, Color::Srgba(DARK_GREY)),
                UiRect::bottom(px(12.0)),
            );

            // 第二行：开始游戏
            spawn_menu_button(
                p,
                START_BUTTON_TEXT,
                34.0,
                ButtonOnMenuPage::StartGameButton,
                ButtonColors::new(START_BUTTON_NORMAL_COLOR.0, START_BUTTON_HOVER_COLOR.0, START_BUTTON_HOVER_COLOR.0),
                UiRect::default(),
            );

            // 第三行：退出程序
            spawn_menu_button(
                p,
                EXIT_BUTTON_TEXT,
                34.0,
                ButtonOnMenuPage::ExitGameButton,
                ButtonColors::new(Color::NONE, Color::Srgba(DARK_GREY), Color::Srgba(DARK_GREY)),
                UiRect::top(px(12.0)),
            );
        });
}

fn place_image(parent: &mut ChildSpawnerCommands) {
    parent.spawn((IconLoader::default().get_image(), Node { width: px(240.0), ..default() }));
}

fn place_title(parent: &mut ChildSpawnerCommands) {
    let style = HanTextStyle::default().with_color(TEXT_COLOR).with_font_size(64.0);
    parent
        .spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::Srgba(DARK_GREEN))))
        .with_children(|parent| {
            parent.spawn((style.text(MENU_TITLE), Node { margin: UiRect::all(px(12.0)), ..default() }));
        });
}

/// 鼠标点击菜单按钮 → 产出 `GameCommand`
pub fn menu_button_clicks(
    query: Query<(&ButtonOnMenuPage, &Pressed), Added<Pressed>>,
    mut commands_writer: MessageWriter<GameCommand>,
) {
    for (btn_tag, _pressed) in &query {
        let command = match btn_tag {
            ButtonOnMenuPage::StartGameButton => GameCommand::StartGame,
            ButtonOnMenuPage::ExitGameButton => GameCommand::ExitApp,
            ButtonOnMenuPage::PlayerCountButton => GameCommand::NextOpponentCount,
        };
        commands_writer.write(command);
    }
}

/// 菜单里的键盘快捷键：C 开局 / P 换对手数 / Q 退出
pub fn menu_key_input(keyboard_input: Res<ButtonInput<KeyCode>>, mut commands_writer: MessageWriter<GameCommand>) {
    if keyboard_input.just_pressed(KeyCode::KeyC) {
        commands_writer.write(GameCommand::StartGame);
    }
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        commands_writer.write(GameCommand::NextOpponentCount);
    }
    if keyboard_input.just_pressed(KeyCode::KeyQ) {
        commands_writer.write(GameCommand::ExitApp);
    }
}

/// 菜单命令处理：真正推进 AppState 与对手数量
pub fn handle_menu_command(
    mut commands_reader: MessageReader<GameCommand>,
    mut app_state: ResMut<NextState<AppState>>,
    mut app_exit_events: MessageWriter<AppExit>,
    mut player_count: ResMut<MatchPlayerCount>,
) {
    for command in commands_reader.read() {
        match command {
            GameCommand::StartGame => app_state.set(AppState::Game),
            GameCommand::ExitApp => {
                app_exit_events.write(AppExit::Success);
            },
            GameCommand::NextOpponentCount => {
                *player_count = match *player_count {
                    MatchPlayerCount::One => MatchPlayerCount::Two,
                    MatchPlayerCount::Two => MatchPlayerCount::Three,
                    MatchPlayerCount::Three => MatchPlayerCount::One,
                };
            },
            // 其余命令只在游戏内生效
            _ => {},
        }
    }
}

/// 按钮三态配色（菜单与游戏共用）
pub fn update_button_colors(
    mut query: Query<(&ButtonColors, &mut BackgroundColor, Option<&Hovered>, Option<&Pressed>)>,
) {
    for (colors, mut background, hovered, pressed) in &mut query {
        // Hovered 是常驻组件、值随指针变化；Pressed 只在按住期间存在
        let is_hovered = hovered.map(|h| h.get()).unwrap_or(false);
        let target = if pressed.is_some() {
            colors.pressed
        } else if is_hovered {
            colors.hovered
        } else {
            colors.normal
        };
        if background.0 != target {
            background.0 = target;
        }
    }
}

pub fn update_player_count_display(
    player_count: Res<MatchPlayerCount>,
    mut text_query: Query<&mut Text>,
    button_query: Query<(&Children, &ButtonOnMenuPage)>,
) {
    if player_count.is_changed() {
        for (children, button_tag) in button_query.iter() {
            if matches!(button_tag, ButtonOnMenuPage::PlayerCountButton) {
                for child in children {
                    if let Ok(mut text) = text_query.get_mut(*child) {
                        **text = format!("对手数量: {}(P)", player_count.count());
                    }
                }
            }
        }
    }
}
