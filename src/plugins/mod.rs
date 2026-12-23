use bevy::{app::App, prelude::*};

use crate::{components::prelude::*, resources::prelude::*, systems::prelude::*};

pub mod prelude {
    pub use super::*;
}

fn turn_pace_ready(wait: Res<TurnWait>) -> bool {
    wait.ready()
}

pub fn splash_plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Splash), splash_setup)
        .add_systems(Update, countdown.run_if(in_state(AppState::Splash)))
        .add_systems(OnExit(AppState::Splash), despawn_screen::<OnSplashScreen>);
}

pub fn menu_plugin(app: &mut App) {
    // GameCommand 只注册一次（见 game_plugin）；menu 与 game 共用同一条消息通道
    app.add_systems(OnEnter(AppState::Menu), show_menu)
        .add_systems(
            Update,
            (menu_key_input, menu_button_clicks, handle_menu_command, update_player_count_display)
                .chain()
                .run_if(in_state(AppState::Menu)),
        )
        .add_systems(OnExit(AppState::Menu), despawn_screen::<OnMenuScreen>);
}

pub fn game_plugin(app: &mut App) {
    app.add_message::<GameCommand>()
        .add_message::<SoundEvent>()
        .init_state::<MatchState>()
        .init_state::<DealPokerInMatch>()
        .init_resource::<SeatBeans>()
        .init_resource::<DealerSeat>()
        .init_resource::<LastBeans>()
        .init_resource::<crate::constants::CardImageAssets>()
        .init_resource::<crate::constants::SoundAssets>()
        .init_resource::<TurnPace>()
        .init_resource::<TurnWait>()
        .init_resource::<UiModalOpen>()
        .add_systems(OnEnter(AppState::Game), (shuffle_cards, setup_match_seats, game_setup, update_stage).chain())
        .add_systems(
            Update,
            (game_key_input, game_button_clicks, handle_game_command)
                .chain()
                .run_if(in_state(AppState::Game)),
        )
        .add_systems(Update, update_button_colors)
        .add_systems(
            Update,
            (
                update_seat_panel_status,
                update_seat_badge_status,
                update_seat_point_status,
                update_dealer_badge,
                update_seat_name_tags,
                tick_ui_tweens,
            )
                .chain()
                .run_if(in_state(AppState::Game)),
        )
        .add_systems(
            Update,
            show_match_result
                .run_if(in_state(AppState::Game))
                .run_if(resource_changed::<MatchOutcome>),
        )
        .add_systems(
            Update,
            (show_seat_beans, spawn_bean_floaters)
                .chain()
                .run_if(in_state(AppState::Game))
                .run_if(resource_changed::<SeatBeans>),
        )
        .add_systems(
            Update,
            show_result_modal
                .run_if(in_state(AppState::Game))
                .run_if(resource_changed::<MatchOutcome>),
        )
        // P2 前置 4.1：AI 出牌节奏延时（先扣时间，再按一次性令牌推进，避免同帧抢跑）
        .add_systems(
            Update,
            (
                tick_turn_wait,
                next_player
                    .run_if(in_state(DealPokerInMatch::End))
                    .run_if(turn_pace_ready),
            )
                .chain()
                .run_if(in_state(AppState::Game)),
        )
        .add_systems(OnEnter(MatchState::SouthTurn), waiting_deal_south)
        .add_systems(OnEnter(MatchState::DealingSouth), deal_south)
        .add_systems(OnEnter(MatchState::EastTurn), deal_east)
        .add_systems(OnEnter(MatchState::NorthTurn), deal_north)
        .add_systems(OnEnter(MatchState::WestTurn), deal_west)
        .add_systems(OnEnter(MatchState::Ended), match_ended)
        .add_systems(OnEnter(MatchState::Idle), (match_cleanup, shuffle_cards, update_stage).chain())
        .add_systems(OnEnter(DealPokerInMatch::Deal), display_pokers)
        .add_systems(OnExit(AppState::Game), (despawn_screen::<OnGameScreen>, cleanup_modal).chain());
}

/// 全局弹层与动效系统（Splash / Menu / Game 全程生效）
pub fn ui_plugin(app: &mut App) {
    app.init_resource::<UiModalOpen>()
        .init_resource::<SoundEnabled>()
        .init_resource::<crate::constants::SoundAssets>()
        .add_systems(
            Update,
            (
                button_click_sounds,
                volume_toggle_clicks,
                sound_toggle_key,
                sync_sound_state,
                exit_confirm_keys,
                modal_button_clicks,
                show_exit_confirm_modal,
                despawn_modal_when_closed,
                play_sounds,
                tick_ui_tweens.run_if(not(in_state(AppState::Game))),
            )
                .chain(),
        )
        .add_systems(OnExit(AppState::Menu), cleanup_modal);
}

pub fn exit_plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Panic), exit_screen);
}

fn exit_screen() {
    // TODO: 换成真正的 Panic 界面（当前只保留日志）
    eprintln!("123-----------");
}
