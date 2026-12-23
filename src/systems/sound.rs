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

/// 音量开关按钮：切换 `SoundEnabled` 并同步 `GlobalVolume` 与按钮文字
pub fn volume_toggle_clicks(
    query: Query<(&VolumeToggleButton, &Children), Added<Pressed>>,
    mut enabled: ResMut<SoundEnabled>,
    mut volume: ResMut<GlobalVolume>,
    mut texts: Query<&mut Text>,
) {
    for (_, children) in &query {
        enabled.0 = !enabled.0;
        volume.volume = if enabled.0 { Volume::Linear(0.6) } else { Volume::Linear(0.0) };
        for child in children {
            if let Ok(mut text) = texts.get_mut(*child) {
                **text = if enabled.0 { "音效：开" } else { "音效：关" }.to_string();
            }
        }
    }
}
