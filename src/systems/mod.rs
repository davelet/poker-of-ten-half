use bevy::prelude::*;

mod setup;
mod splash;
mod menu;
mod game;
mod exit;
mod ui_anim;
mod ui_modal;
mod sound;

pub mod prelude {
    pub use super::{despawn_screen, game::*, menu::*, setup::*, sound::*, splash::*, ui_anim::*, ui_modal::*};
}

pub fn despawn_screen<T: Component>(to_despawn: Query<Entity, With<T>>, mut commands: Commands) {
    for entity in &to_despawn {
        // 0.16 起 despawn 默认递归，despawn_recursive 已被移除
        commands.entity(entity).despawn();
    }
}
