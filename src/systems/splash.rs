use bevy::prelude::*;

use crate::{components::prelude::*, constants::*, resources::prelude::*};

pub fn splash_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut font_assets: ResMut<FontAssets>,
    mut image_assets: ResMut<ImageAssets>,
) {
    // 字体与 Logo 只在启动时加载一次，句柄同时写进资源与全局 OnceLock：
    // 资源给需要显式依赖的系统注入，OnceLock 供 `HanTextStyle::default()` 使用。
    let font_handle: Handle<Font> = asset_server.load(APP_FONT);
    let _ = HAN_FONT.set(font_handle.clone());
    font_assets.han_font = Some(font_handle);

    let icon_handle: Handle<Image> = asset_server.load(APP_ICON);
    let _ = ICON_IMAGE.set(icon_handle.clone());
    image_assets.app_icon = Some(icon_handle.clone());

    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: percent(100.0),
                height: percent(100.0),
                ..default()
            },
            OnSplashScreen,
        ))
        .with_children(|parent| {
            // 宽度固定 200px，高度按图片比例自动撑开
            parent.spawn((ImageNode::new(icon_handle), Node { width: px(200.0), ..default() }));
        });

    commands.insert_resource(SplashTimer { timer: Timer::from_seconds(1.0, TimerMode::Once) });
}

pub fn countdown(mut game_state: ResMut<NextState<AppState>>, time: Res<Time>, mut timer: ResMut<SplashTimer>) {
    if timer.tick(time.delta()).is_finished() {
        game_state.set(AppState::Menu);
    }
}
