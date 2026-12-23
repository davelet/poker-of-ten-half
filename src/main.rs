// Bevy 系统通过函数参数注入 Query / Res，参数个数与 Query 元组复杂度由 ECS 决定，
// 强行拆分只会增加无意义的间接层；仅统一放开这两项风格告警。
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

use std::panic;

use bevy::{
    asset::AssetMetaCheck,
    audio::{GlobalVolume, Volume},
    prelude::*,
};
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, WindowMode, WindowResizeConstraints};
use constants::PANIC_FLAG;
use plugins::prelude::*;
use resources::prelude::*;
use systems::prelude::*;

mod components;
mod systems;
mod resources;
mod plugins;
mod constants;
mod rules;
mod theme;

// Create a prelude module for commonly used types
pub mod prelude {
    pub use crate::components::prelude::*;
    pub use crate::resources::prelude::*;
    pub use crate::systems::prelude::*;
    pub use bevy::prelude::*;
}

/// Web 端由 `wasm-bindgen` 的 `init()` 自动调用 `main()`；
/// 桌面端保持普通 `fn main()` 入口。
// js_name 避免与 rustc 为 wasm32-unknown-unknown 生成的 `main` 导出重名
#[cfg_attr(
    target_arch = "wasm32",
    wasm_bindgen::prelude::wasm_bindgen(start, js_name = "__poker_start")
)]
pub fn main() {
    {
        panic::set_hook(Box::new(move |panic_info| {
            eprintln!("应用发生了错误: {}", panic_info);
            let _ = PANIC_FLAG.set(true);
        }));
    }
    let primary_window = primary_window_config();
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(primary_window),
                    ..default()
                }),
        )
        .add_plugins((splash_plugin, menu_plugin, game_plugin, ui_plugin, exit_plugin))
        .insert_resource(MatchPlayerCount::default())
        .insert_resource(SoundEnabled(true))
        .insert_resource(GlobalVolume::new(Volume::Linear(0.6)))
        .init_resource::<constants::FontAssets>()
        .init_resource::<constants::ImageAssets>()
        .init_resource::<constants::CardImageAssets>()
        .init_resource::<constants::SoundAssets>()
        .init_resource::<StopOrderCounter>()
        .init_resource::<MatchOutcome>()
        .init_resource::<DeckCount>()
        .init_resource::<TurnPace>()
        .init_resource::<TurnWait>()
        .init_resource::<LastBeans>()
        .init_resource::<UiModalOpen>()
        .init_state::<AppState>()
        .add_systems(Startup, setup)
        .add_systems(Update, check_panic_and_switch_state)
        .run();
}

/// 按目标平台配置主窗口：
/// - 桌面端：启动即无边框全屏，最小 1280×720；
/// - Web 端：绑定 `index.html` 的 `#game-canvas`，固定 1280×720 逻辑分辨率，
///   由页面 CSS/JS 等比缩放铺满视口（不请求浏览器全屏、不设最小尺寸限制）。
#[cfg(target_arch = "wasm32")]
fn primary_window_config() -> Window {
    Window {
        canvas: Some("#game-canvas".to_string()),
        fit_canvas_to_parent: true,
        // 默认 1280×720（WindowResolution::default）；不覆盖 DPR，
        // 让高 DPI 屏幕以 1280×720 逻辑坐标渲染、物理像素翻倍保持清晰。
        ..default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn primary_window_config() -> Window {
    Window {
        // 启动即无边框全屏（铺满当前显示器，无标题栏/边框）
        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        resize_constraints: WindowResizeConstraints {
            min_width: theme::WINDOW_MIN_WIDTH,
            min_height: theme::WINDOW_MIN_HEIGHT,
            ..default()
        },
        ..default()
    }
}

fn check_panic_and_switch_state(
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if PANIC_FLAG.get().copied().unwrap_or(false) && *state.get() != AppState::Panic {
        next_state.set(AppState::Panic);
    }
}
