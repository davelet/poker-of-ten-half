//! P2 音效播放与音量开关（使用 Bevy 自带 `bevy_audio`，无新第三方依赖）。

use bevy::{
    audio::{AudioPlayer, PlaybackSettings, Volume},
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};

use crate::{components::prelude::*, constants::*, resources::prelude::*};

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEvent {
    Deal,
    Click,
    Result,
}

/// 一次性音效实体：`PlaybackSettings::DESPAWN` 播完自动销毁，不会累积实体
pub fn play_sounds(
    mut events: MessageReader<SoundEvent>,
    assets: Res<SoundAssets>,
    enabled: Res<SoundEnabled>,
    mut commands: Commands,
) {
    for event in events.read() {
        if !enabled.0 {
            continue;
        }
        let handle = match event {
            SoundEvent::Deal => &assets.deal,
            SoundEvent::Click => &assets.click,
            SoundEvent::Result => &assets.result,
        };
        if let Some(handle) = handle {
            commands.spawn((AudioPlayer::new(handle.clone()), PlaybackSettings::DESPAWN));
        }
    }
}

/// 所有按钮点击统一发 click 音效（含菜单、对局、弹层、音量开关）
pub fn button_click_sounds(
    query: Query<(), (With<Button>, Added<Pressed>)>,
    mut writer: MessageWriter<SoundEvent>,
) {
    if query.iter().next().is_some() {
        writer.write(SoundEvent::Click);
    }
}

/// 音量开关按钮：翻转 `SoundEnabled`（音量与文案由 `sync_sound_state` 统一落地）
pub fn volume_toggle_clicks(query: Query<&VolumeToggleButton, Added<Pressed>>, mut enabled: ResMut<SoundEnabled>) {
    if query.iter().next().is_some() {
        enabled.0 = !enabled.0;
    }
}

/// `S` 键切换音效（菜单、对局、弹层都能用；单字母，不叠加功能键）
pub fn sound_toggle_key(keyboard_input: Res<ButtonInput<KeyCode>>, mut enabled: ResMut<SoundEnabled>) {
    if keyboard_input.just_pressed(KeyCode::KeyS) {
        enabled.0 = !enabled.0;
    }
}

/// 开关状态落地：同步 `GlobalVolume` 与音量按钮文案
pub fn sync_sound_state(
    enabled: Res<SoundEnabled>,
    mut volume: ResMut<GlobalVolume>,
    toggle_query: Query<&Children, With<VolumeToggleButton>>,
    mut texts: Query<&mut Text>,
) {
    if !enabled.is_changed() {
        return;
    }
    volume.volume = if enabled.0 { Volume::Linear(0.6) } else { Volume::Linear(0.0) };
    let label = if enabled.0 { VOLUME_ON_TEXT } else { VOLUME_OFF_TEXT };
    for children in &toggle_query {
        for child in children {
            if let Ok(mut text) = texts.get_mut(*child) {
                **text = label.to_string();
            }
        }
    }
}
