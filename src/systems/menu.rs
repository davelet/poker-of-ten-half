use bevy::picking::hover::Hovered;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;
use bevy::prelude::*;

use crate::{
    components::prelude::*, constants::*, resources::prelude::*,
    systems::ui_anim::start_hover_tween, theme::*, AppState,
};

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
            BackgroundColor(PANEL),
            OnMenuScreen,
        ))
        .with_children(|parent| {
            place_image(parent);
            place_title(parent);
            place_stepper(parent, &player_count);
            place_buttons(parent);
            place_shortcuts(parent);
        });
}

/// 菜单里的一颗按钮：统一尺寸、三态配色、圆角/描边与文字颜色联动。
fn spawn_menu_button(
    parent: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    width: f32,
    height: f32,
    font_size: f32,
    kind: ThemeButtonKind,
    tag: ButtonOnMenuPage,
    margin: UiRect,
) {
    let colors = button_colors(kind);
    let text_color = button_text_color(kind, false);
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: px(width),
                height: px(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin,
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
            parent.spawn(HanTextStyle::default().with_color(text_color).with_font_size(font_size).text(label));
        });
}

fn place_image(parent: &mut ChildSpawnerCommands) {
    parent.spawn((IconLoader::default().get_image(), Node { width: px(240.0), ..default() }));
}

fn place_title(parent: &mut ChildSpawnerCommands) {
    let style = HanTextStyle::default().with_color(TEXT_ON_DARK).with_font_size(FONT_DISPLAY);
    parent.spawn((style.text(MENU_TITLE), Node { margin: UiRect::vertical(px(20.0)), ..default() }));
}

/// 对手数量 stepper：`[−] 1 个对手 [+]`
fn place_stepper(parent: &mut ChildSpawnerCommands, player_count: &MatchPlayerCount) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            margin: UiRect::bottom(px(24.0)),
            ..default()
        })
        .with_children(|p| {
            spawn_menu_button(
                p,
                "− M",
                64.0,
                BUTTON_HEIGHT,
                FONT_BODY,
                ThemeButtonKind::Secondary,
                ButtonOnMenuPage::PrevOpponentCountButton,
                UiRect::default(),
            );
            p.spawn((
                HanTextStyle::default()
                    .with_color(TEXT_ON_DARK)
                    .with_font_size(FONT_H1)
                    .text(format!("{} 个对手", player_count.count())),
                Node {
                    width: px(180.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                OpponentCountLabel,
            ));
            spawn_menu_button(
                p,
                "+ P",
                64.0,
                BUTTON_HEIGHT,
                FONT_BODY,
                ThemeButtonKind::Secondary,
                ButtonOnMenuPage::NextOpponentCountButton,
                UiRect::default(),
            );
        });
}

fn place_buttons(parent: &mut ChildSpawnerCommands) {
    spawn_menu_button(
        parent,
        START_BUTTON_TEXT,
        260.0,
        48.0,
        FONT_BODY,
        ThemeButtonKind::Primary,
        ButtonOnMenuPage::StartGameButton,
        UiRect::default(),
    );
    spawn_menu_button(
        parent,
        EXIT_BUTTON_TEXT,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
        FONT_BODY,
        ThemeButtonKind::Secondary,
        ButtonOnMenuPage::ExitGameButton,
        UiRect::top(px(16.0)),
    );
}

fn place_shortcuts(parent: &mut ChildSpawnerCommands) {
    let style = HanTextStyle::default().with_color(TEXT_MUTED).with_font_size(FONT_SUB);
    parent.spawn((style.text(MENU_SHORTCUTS_TEXT), Node { margin: UiRect::top(px(24.0)), ..default() }));
}

/// 鼠标点击菜单按钮 → 产出 `GameCommand`（退出确认弹层开启时屏蔽底层按钮）
pub fn menu_button_clicks(
    query: Query<(&ButtonOnMenuPage, &Pressed), Added<Pressed>>,
    modal: Res<UiModalOpen>,
    mut commands_writer: MessageWriter<GameCommand>,
) {
    if modal.is_open() {
        return;
    }
    for (btn_tag, _pressed) in &query {
        let command = match btn_tag {
            ButtonOnMenuPage::StartGameButton => GameCommand::StartGame,
            ButtonOnMenuPage::ExitGameButton => GameCommand::ExitApp,
            ButtonOnMenuPage::PrevOpponentCountButton => GameCommand::StepOpponentCount(-1),
            ButtonOnMenuPage::NextOpponentCountButton => GameCommand::StepOpponentCount(1),
        };
        commands_writer.write(command);
    }
}

/// 菜单里的键盘快捷键（单字母 + 回车）：
/// `C` / 回车 开局、`P` 加一个对手、`M` 减一个对手、`Q` 退出（弹层开启时屏蔽）
pub fn menu_key_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    modal: Res<UiModalOpen>,
    mut commands_writer: MessageWriter<GameCommand>,
) {
    if modal.is_open() {
        return;
    }
    let enter = keyboard_input.just_pressed(KeyCode::Enter) || keyboard_input.just_pressed(KeyCode::NumpadEnter);
    if keyboard_input.just_pressed(KeyCode::KeyC) || enter {
        commands_writer.write(GameCommand::StartGame);
    }
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        commands_writer.write(GameCommand::StepOpponentCount(1));
    }
    if keyboard_input.just_pressed(KeyCode::KeyM) {
        commands_writer.write(GameCommand::StepOpponentCount(-1));
    }
    if keyboard_input.just_pressed(KeyCode::KeyQ) {
        commands_writer.write(GameCommand::ExitApp);
    }
}

/// 菜单命令处理：真正推进 AppState 与对手数量
pub fn handle_menu_command(
    mut commands_reader: MessageReader<GameCommand>,
    mut app_state: ResMut<NextState<AppState>>,
    mut modal: ResMut<UiModalOpen>,
    mut player_count: ResMut<MatchPlayerCount>,
) {
    for command in commands_reader.read() {
        match command {
            GameCommand::StartGame => {
                if *modal != UiModalOpen::ExitConfirm {
                    app_state.set(AppState::Game);
                }
            },
            GameCommand::ExitApp => {
                if *modal == UiModalOpen::None {
                    *modal = UiModalOpen::ExitConfirm;
                }
            },
            GameCommand::StepOpponentCount(step) => {
                let current = player_count.count() as i8;
                let next = (current + step).clamp(1, 3) as u8;
                *player_count = match next {
                    1 => MatchPlayerCount::One,
                    2 => MatchPlayerCount::Two,
                    _ => MatchPlayerCount::Three,
                };
            },
            // 其余命令只在游戏内生效
            _ => {},
        }
    }
}

/// 按钮三态配色与文字颜色联动（菜单与游戏共用）；F11：背景色 120ms 插值
pub fn update_button_colors(
    mut commands: Commands,
    mut query: Query<(
        Entity,
        &ButtonColors,
        &mut BackgroundColor,
        Option<&UiTween>,
        Option<&Hovered>,
        Option<&Pressed>,
    )>,
    themed_query: Query<(&ThemeButtonKind, Option<&Hovered>, Option<&Pressed>, &Children)>,
    mut text_colors: Query<&mut TextColor>,
) {
    for (entity, colors, background, tween, hovered, pressed) in &mut query {
        // Hovered 是常驻组件、值随指针变化；Pressed 只在按住期间存在
        let is_hovered = hovered.map(|h| h.get()).unwrap_or(false);
        let target = if pressed.is_some() {
            colors.pressed
        } else if is_hovered {
            colors.hovered
        } else {
            colors.normal
        };
        let already_tweening = tween.is_some_and(|t| {
            matches!(t.kind, crate::components::prelude::TweenKind::BackgroundColor { to, .. } if to == target)
        });
        if background.0 != target && !already_tweening {
            start_hover_tween(&mut commands, entity, background.0, target);
        }
    }

    for (kind, hovered, pressed, children) in &themed_query {
        let active = pressed.is_some() || hovered.map(|h| h.get()).unwrap_or(false);
        let target = button_text_color(*kind, active);
        for child in children {
            if let Ok(mut color) = text_colors.get_mut(*child) {
                if color.0 != target {
                    color.0 = target;
                }
            }
        }
    }
}

/// 对手数量变化时刷新 stepper 中间的数值文本
pub fn update_player_count_display(
    player_count: Res<MatchPlayerCount>,
    mut label_query: Query<&mut Text, With<OpponentCountLabel>>,
) {
    if player_count.is_changed() {
        for mut text in &mut label_query {
            **text = format!("{} 个对手", player_count.count());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Captured(Vec<GameCommand>);

    fn capture(mut reader: MessageReader<GameCommand>, mut out: ResMut<Captured>) {
        out.0.extend(reader.read().copied());
    }

    /// 按下一颗键，返回菜单产出的命令
    fn press(modal: UiModalOpen, key: KeyCode) -> Vec<GameCommand> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<GameCommand>()
            .insert_resource(modal)
            .init_resource::<Captured>()
            .add_systems(Update, (menu_key_input, capture).chain());
        let mut input = ButtonInput::<KeyCode>::default();
        input.press(key);
        app.insert_resource(input);
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<Captured>().0)
    }

    #[test]
    fn every_menu_button_has_a_single_letter_hotkey() {
        assert_eq!(press(UiModalOpen::None, KeyCode::KeyC), vec![GameCommand::StartGame], "C 开局");
        assert_eq!(press(UiModalOpen::None, KeyCode::Enter), vec![GameCommand::StartGame], "回车开局");
        assert_eq!(press(UiModalOpen::None, KeyCode::KeyP), vec![GameCommand::StepOpponentCount(1)], "P 加对手");
        assert_eq!(press(UiModalOpen::None, KeyCode::KeyM), vec![GameCommand::StepOpponentCount(-1)], "M 减对手");
        assert_eq!(press(UiModalOpen::None, KeyCode::KeyQ), vec![GameCommand::ExitApp], "Q 退出");
    }

    #[test]
    fn menu_hotkeys_are_blocked_while_a_modal_is_open() {
        assert!(press(UiModalOpen::ExitConfirm, KeyCode::Enter).is_empty());
        assert!(press(UiModalOpen::ExitConfirm, KeyCode::KeyC).is_empty());
    }
}
