//! 完整对局的 headless 集成测试。
//!
//! 用 `MinimalPlugins` + `StatesPlugin` + `InputPlugin` 搭一个不带渲染的 App，
//! 手动驱动 `game_plugin` 里的全部系统，验证一局能不能正常打完、会不会卡死、
//! 牌数是否守恒。

use bevy::input::InputPlugin;
use bevy::state::app::StatesPlugin;

use crate::plugins::game_plugin;
use crate::systems::setup::create_deck;

use super::*;

/// 测试里的按键请求
#[derive(Resource, Default)]
struct InputRequest {
    restart: bool,
    /// 无视回合，一直按 N（模拟乱按 / 试图抢牌）
    spam_n: bool,
    /// 先要一张牌，然后按 J 停牌
    one_card_then_stop: bool,
}

/// 模拟玩家操作：
/// - 轮到自己且没爆点时按 N 要牌（一直要到拿满 5 张或爆点）
/// - `restart` 为真时按 R 重开
fn player_input(
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    state: Res<State<MatchState>>,
    skip_turn_query: Query<&SkipTurn>,
    hand_query: Query<(&PokerCard, &PokerCardStatus)>,
    request: Res<InputRequest>,
) {
    // 每帧重建输入，绕开 InputPlugin 在 PreUpdate 里清除 just_pressed 的行为
    let mut fresh = ButtonInput::<KeyCode>::default();
    if request.restart {
        fresh.press(KeyCode::KeyR);
    } else if request.spam_n {
        fresh.press(KeyCode::KeyN);
    } else if request.one_card_then_stop {
        if *state.get() == MatchState::SouthTurn {
            let held = hand_query
                .iter()
                .filter(|(_, status)| matches!(**status, PokerCardStatus::OnHand(seat) if seat == MatchState::DealingSouth))
                .count();
            if held == 0 {
                fresh.press(KeyCode::KeyN);
            } else {
                fresh.press(KeyCode::KeyJ);
            }
        }
    } else {
        let already_out = skip_turn_query.iter().any(|t| t.0 == MatchState::DealingSouth);
        if *state.get() == MatchState::SouthTurn && !already_out {
            fresh.press(KeyCode::KeyN);
        }
    }
    *keyboard = fresh;
}

/// 搭一个不带渲染的 App：直接装配真实的 `game_plugin`，
/// 只额外接入输入模拟与牌堆初始化，避免测试里的系统列表与线上实现漂移。
fn game_app(player_count: MatchPlayerCount) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, InputPlugin))
        .init_state::<AppState>()
        .insert_resource(player_count)
        .init_resource::<InputRequest>()
        .init_resource::<StopOrderCounter>()
        .init_resource::<MatchOutcome>()
        .init_resource::<DeckCount>()
        .add_systems(Startup, create_deck)
        .add_plugins(game_plugin)
        .add_systems(Update, player_input.before(game_key_input).run_if(in_state(AppState::Game)));
    app
}

/// 某位玩家当前手上的牌数
fn hand_size(app: &mut App, owner: MatchState) -> usize {
    let world = app.world_mut();
    let mut query = world.query::<(&PokerCard, &PokerCardStatus)>();
    query
        .iter(&*world)
        .filter(|(_, status)| matches!(**status, PokerCardStatus::OnHand(o) if o == owner))
        .count()
}

/// 牌堆 / 手牌 / 废牌堆 / 未洗牌的数量分布
fn status_counts(app: &mut App) -> (usize, usize, usize, usize) {
    let world = app.world_mut();
    let mut query = world.query::<&PokerCardStatus>();
    let mut on_table = 0;
    let mut on_hand = 0;
    let mut used = 0;
    let mut on_deck = 0;
    for status in query.iter(&*world) {
        match *status {
            PokerCardStatus::OnTable => on_table += 1,
            PokerCardStatus::OnHand(_) => on_hand += 1,
            PokerCardStatus::Used => used += 1,
            PokerCardStatus::OnDeck => on_deck += 1,
        }
    }
    (on_table, on_hand, used, on_deck)
}

/// 跑到本局结束，返回 (结束用了几帧, 终局各玩家手牌数, 本局手牌总数)
fn play_round(app: &mut App, max_frames: usize) -> (usize, Vec<(MatchState, usize)>, usize) {
    // 先跑一帧让 Startup 建好牌堆。Bevy 把 StateTransition 排在 Startup 之前，
    // 真实流程里玩家要先经过 Splash / Menu 才进对局，这里也照做。
    app.update();

    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);

    let seats = [MatchState::DealingSouth, MatchState::EastTurn, MatchState::NorthTurn, MatchState::WestTurn];
    let mut last_hands = Vec::new();
    let mut frames = 0;
    let mut dealt = 0;

    while frames < max_frames {
        frames += 1;
        app.update();

        let hands: Vec<(MatchState, usize)> = seats.iter().map(|&seat| (seat, hand_size(app, seat))).collect();
        // 本局结束后手上的牌会被弃掉，所以取过程中的最大值作为「发出过多少张牌」
        dealt = dealt.max(hands.iter().map(|(_, size)| *size).sum());
        last_hands = hands;

        if *app.world().resource::<State<MatchState>>().get() == MatchState::Ended {
            break;
        }
    }
    (frames, last_hands, dealt)
}

#[test]
fn two_opponents_round_finishes_without_stuck() {
    let mut app = game_app(MatchPlayerCount::Two);
    let (frames, hands, dealt) = play_round(&mut app, 3000);

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Ended,
        "对局应在有限帧内结束（实际跑了 {frames} 帧）"
    );
    assert!(dealt > 0, "本局应该发出过牌，实际发出 {dealt} 张");

    // 牌数守恒：牌堆 + 手牌 + 废牌 + 未洗牌 = 54
    let (on_table, on_hand, used, on_deck) = status_counts(&mut app);
    assert_eq!(on_table + on_hand + used + on_deck, 54, "总牌数不守恒");
    assert_eq!(on_hand, 0, "本局结束后手上不应剩牌");
    assert_eq!(on_deck, 0, "牌应已洗入牌堆");

    // 每位参与的玩家手牌都不超过 5 张
    for (seat, size) in &hands {
        assert!(*size <= 5, "{seat:?} 手里有 {size} 张，超过 5 张上限");
    }

    println!("2 个对手：{frames} 帧结束，本局发出 {dealt} 张牌，牌堆剩 {on_table}，废牌 {used}");
}

#[test]
fn one_opponent_round_finishes_without_stuck() {
    let mut app = game_app(MatchPlayerCount::One);
    let (frames, hands, dealt) = play_round(&mut app, 3000);

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Ended,
        "对局应在有限帧内结束（实际跑了 {frames} 帧）"
    );
    assert!(dealt > 0, "本局应该发出过牌，实际发出 {dealt} 张");

    let (on_table, on_hand, used, on_deck) = status_counts(&mut app);
    assert_eq!(on_table + on_hand + used + on_deck, 54, "总牌数不守恒");

    for (seat, size) in &hands {
        assert!(*size <= 5, "{seat:?} 手里有 {size} 张，超过 5 张上限");
    }

    println!("1 个对手：{frames} 帧结束，本局发出 {dealt} 张牌");
}

#[test]
fn three_opponents_round_finishes_without_stuck() {
    let mut app = game_app(MatchPlayerCount::Three);
    let (frames, hands, dealt) = play_round(&mut app, 3000);

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Ended,
        "对局应在有限帧内结束（实际跑了 {frames} 帧）"
    );
    assert!(dealt > 0, "本局应该发出过牌，实际发出 {dealt} 张");

    let (on_table, on_hand, used, on_deck) = status_counts(&mut app);
    assert_eq!(on_table + on_hand + used + on_deck, 54, "总牌数不守恒");

    for (seat, size) in &hands {
        assert!(*size <= 5, "{seat:?} 手里有 {size} 张，超过 5 张上限");
    }

    println!("3 个对手：{frames} 帧结束，本局发出 {dealt} 张牌");
}

#[test]
fn restarting_with_r_clears_the_table() {
    let mut app = game_app(MatchPlayerCount::Two);
    play_round(&mut app, 3000);

    // 按 R 重新开始
    app.world_mut().resource_mut::<InputRequest>().restart = true;
    app.update();
    app.world_mut().resource_mut::<InputRequest>().restart = false;

    // R 在下一帧的 StateTransition 生效：Idle -> match_cleanup
    app.update();

    let (on_table, on_hand, used, on_deck) = status_counts(&mut app);
    assert_eq!(on_table, 54, "重开后 54 张牌应全部回到牌堆，实际在牌堆 {on_table} 张");
    assert_eq!(on_hand, 0);
    assert_eq!(used, 0);
    assert_eq!(on_deck, 0);
}

/// 观察一段时间内玩家的手牌数峰值
fn peak_hand_size(app: &mut App, owner: MatchState, frames: usize) -> usize {
    let mut peak = 0;
    for _ in 0..frames {
        app.update();
        peak = peak.max(hand_size(app, owner));
    }
    peak
}

#[test]
fn player_cannot_exceed_five_cards_even_when_spamming_n() {
    let mut app = game_app(MatchPlayerCount::One);
    app.update();
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);
    app.update();

    // 无视回合一直按 N：既不能抢牌，也不能突破 5 张上限
    app.world_mut().resource_mut::<InputRequest>().spam_n = true;
    let peak = peak_hand_size(&mut app, MatchState::DealingSouth, 400);

    assert!(peak <= 5, "玩家手牌峰值 {peak} 超过 5 张上限");
    println!("连按 N 400 帧，玩家手牌峰值 = {peak}");
}

#[test]
fn player_cannot_draw_after_pressing_stop() {
    let mut app = game_app(MatchPlayerCount::One);
    app.update();
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);
    app.update();

    // 先要一张牌，然后按 J 宣布停牌
    app.world_mut().resource_mut::<InputRequest>().one_card_then_stop = true;
    let mut stopped = false;
    for _ in 0..200 {
        app.update();
        let world = app.world_mut();
        let mut query = world.query::<&SkipTurn>();
        if query.iter(&*world).any(|t| t.0 == MatchState::DealingSouth) {
            stopped = true;
            break;
        }
    }
    assert!(stopped, "玩家应当能按 J 停牌");
    let after_stop = hand_size(&mut app, MatchState::DealingSouth);
    assert_eq!(after_stop, 1, "停牌时手上应只有 1 张牌");

    // 停牌之后继续乱按 N，不应该再拿到牌。
    // 注意手牌数在轮次结束时会归零（牌被弃进废牌堆），所以只能断言「不再变多」。
    app.world_mut().resource_mut::<InputRequest>().one_card_then_stop = false;
    app.world_mut().resource_mut::<InputRequest>().spam_n = true;
    let peak = peak_hand_size(&mut app, MatchState::DealingSouth, 300);

    assert!(peak <= after_stop, "停牌后不应再拿到新牌（峰值 {peak} > {after_stop}）");
    println!("停牌后连按 N 300 帧，手牌峰值 = {peak}");
}

#[test]
fn round_produces_a_winner_and_a_result_text() {
    let mut app = game_app(MatchPlayerCount::Two);
    play_round(&mut app, 3000);

    let outcome = app.world().resource::<MatchOutcome>();
    assert!(outcome.winner.is_some(), "一轮结束后应产生赢家");
    assert!(!outcome.text.is_empty(), "应生成结算文本：{}", outcome.text);
    println!("结算文本：{}", outcome.text);
}

#[test]
fn beans_accumulate_across_rounds_and_reset_on_new_game() {
    let mut app = game_app(MatchPlayerCount::Two);
    play_round(&mut app, 3000);

    // 第一轮：庄家与每个参与的闲家逐对结算，豆子只在玩家间转移
    let beans_after_round1 = *app.world().resource::<SeatBeans>();
    assert_eq!(
        beans_after_round1.beans.iter().sum::<i32>(),
        INITIAL_BEANS * 4,
        "结算后豆子总和应守恒"
    );
    assert!(
        beans_after_round1.beans.iter().any(|&b| b != INITIAL_BEANS),
        "一轮结束后应至少有一家的豆子发生变化"
    );
    assert!(
        beans_after_round1
            .beans
            .iter()
            .all(|&b| (b - INITIAL_BEANS) % ROUND_BET == 0),
        "豆子变动应是注额的整数倍"
    );

    // 按 R 重开本轮：豆子不清零（跨轮累计），重开后接着打完第二轮
    app.world_mut().resource_mut::<InputRequest>().restart = true;
    app.update();
    app.world_mut().resource_mut::<InputRequest>().restart = false;
    app.update();
    assert_eq!(
        *app.world().resource::<SeatBeans>(),
        beans_after_round1,
        "按 R 重开不应清零豆子"
    );

    let mut frames = 0;
    while frames < 3000 {
        frames += 1;
        app.update();
        if *app.world().resource::<State<MatchState>>().get() == MatchState::Ended {
            break;
        }
    }
    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Ended,
        "第二轮应在有限帧内结束"
    );
    let beans_after_round2 = *app.world().resource::<SeatBeans>();
    assert_eq!(
        beans_after_round2.beans.iter().sum::<i32>(),
        INITIAL_BEANS * 4,
        "第二轮结算后豆子总和仍应守恒"
    );
    assert_ne!(
        beans_after_round2, beans_after_round1,
        "第二轮结算后豆子应有新的变动（累计生效）"
    );

    // 从菜单开新对局：豆子重置回初始值
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Menu);
    app.update();
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);
    app.update();
    app.update();
    assert_eq!(
        *app.world().resource::<SeatBeans>(),
        SeatBeans::default(),
        "新对局应把豆子重置回初始值"
    );
}

#[test]
fn reentering_game_from_menu_starts_a_fresh_playable_round() {
    let mut app = game_app(MatchPlayerCount::Two);
    play_round(&mut app, 3000);
    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Ended,
        "前置条件：上一局应已结束"
    );
    let outcome_before = app.world().resource::<MatchOutcome>().text.clone();
    assert!(!outcome_before.is_empty(), "上一局应留下结算文本");

    // 回菜单，再从菜单开始新对局
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Menu);
    app.update();
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);
    app.update();
    app.update();

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::SouthTurn,
        "再次开局应回到「等玩家操作」，不能停在 Ended"
    );
    let outcome = app.world().resource::<MatchOutcome>();
    assert!(outcome.text.is_empty() && outcome.winner.is_none(), "新对局不应显示上一局结算");

    let (on_table, on_hand, used, on_deck) = status_counts(&mut app);
    assert_eq!((on_table, on_hand, used, on_deck), (54, 0, 0, 0), "新对局应是一整副新牌");

    // 玩家按 N 能正常拿到第一张牌
    let before = hand_size(&mut app, MatchState::DealingSouth);
    for _ in 0..6 {
        app.update();
    }
    assert!(hand_size(&mut app, MatchState::DealingSouth) > before, "再次开局后按 N 应能要牌");
}

#[test]
fn stopping_after_all_bots_stopped_ends_the_round_instead_of_looping() {
    let mut app = game_app(MatchPlayerCount::One);
    app.update();
    app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);
    app.update();

    // 玩家要一张牌后按 J 停牌。此时对手已经拿过牌并停牌，
    // 轮转时必须能正常走到「全员停牌 → 本轮结束」，不能来回跳死循环。
    app.world_mut().resource_mut::<InputRequest>().one_card_then_stop = true;
    let mut frames = 0;
    while frames < 600 {
        frames += 1;
        app.update();
        if *app.world().resource::<State<MatchState>>().get() == MatchState::Ended {
            break;
        }
    }

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Ended,
        "本轮应在有限帧内结束（实际 {frames} 帧），不能陷入状态死循环"
    );
    println!("玩家最后停牌，本轮在 {frames} 帧内结束");
}
