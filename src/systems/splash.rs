use bevy::prelude::*;

use crate::{components::prelude::*, constants::*, resources::prelude::*, theme::*};

pub fn splash_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut font_assets: ResMut<FontAssets>,
    mut image_assets: ResMut<ImageAssets>,
    mut card_images: ResMut<CardImageAssets>,
    mut sound_assets: ResMut<SoundAssets>,
) {
    // 字体与 Logo 只在启动时加载一次，句柄同时写进资源与全局 OnceLock：
    // 资源给需要显式依赖的系统注入，OnceLock 供 `HanTextStyle::default()` 使用。
    let font_handle: Handle<Font> = asset_server.load(APP_FONT);
    let _ = HAN_FONT.set(font_handle.clone());
    font_assets.han_font = Some(font_handle);

    let icon_handle: Handle<Image> = asset_server.load(APP_ICON);
    let _ = ICON_IMAGE.set(icon_handle.clone());
    image_assets.app_icon = Some(icon_handle.clone());

    // P2 资产：54 张牌面 + 卡背 + 毡面暗纹 + 三件音效
    for suite in [PokerSuiteEnum::Spade, PokerSuiteEnum::Heart, PokerSuiteEnum::Diamond, PokerSuiteEnum::Club] {
        for rank in 1..=13i8 {
            let path = CardImageAssets::path_of(suite, rank);
            card_images.faces.insert(
                (CardImageAssets::suite_index(suite), rank),
                asset_server.load(path),
            );
        }
    }
    for rank in [-1i8, -2] {
        let path = CardImageAssets::path_of(PokerSuiteEnum::Joker, rank);
        card_images.faces.insert((4, rank), asset_server.load(path));
    }
    card_images.back = Some(asset_server.load(CARD_BACK_IMAGE));
    card_images.felt = Some(asset_server.load(FELT_PATTERN_IMAGE));
    sound_assets.deal = Some(asset_server.load(SOUND_DEAL));
    sound_assets.click = Some(asset_server.load(SOUND_CLICK));
    sound_assets.result = Some(asset_server.load(SOUND_RESULT));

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
            // 宽度固定 200px，高度按图片比例自动撑开；UiTransform 供 F12 淡出使用
            parent.spawn((
                ImageNode::new(icon_handle),
                Node { width: px(200.0), ..default() },
                UiTransform::IDENTITY,
                SplashLogo,
            ));
        });

    commands.insert_resource(SplashTimer { timer: Timer::from_seconds(1.0, TimerMode::Once) });
}

/// Splash 1s：末尾 300ms 淡出 logo，随后切到菜单（F12）
pub fn countdown(
    mut game_state: ResMut<NextState<AppState>>,
    time: Res<Time>,
    mut timer: ResMut<SplashTimer>,
    mut commands: Commands,
    logo_query: Query<Entity, (With<SplashLogo>, Without<UiTween>)>,
) {
    if timer.tick(time.delta()).is_finished() {
        game_state.set(AppState::Menu);
        return;
    }
    if timer.remaining().as_secs_f32() <= SPLASH_FADE_DURATION {
        for entity in &logo_query {
            commands.entity(entity).insert(UiTween::once(
                SPLASH_FADE_DURATION,
                TweenKind::FadeOut { from: 1.0, to: 0.0 },
            ));
        }
    }
}
