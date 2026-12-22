use core::panic;

use bevy::{
    color::palettes::css::*,
    input::{
        keyboard::{Key, KeyboardInput},
        ButtonState,
    },
    prelude::*,
};
use rand::seq::SliceRandom;
use setup::prelude::*;

use crate::{components::prelude::*, constants::*, resources::prelude::*, rules::*};

mod setup;

#[cfg(test)]
mod play_tests;



pub fn shuffle_cards(mut commands: Commands, poker_query: Query<(Entity, &PokerCard)>) {
    let mut shuffled_cards: Vec<PokerCard> = poker_query.iter().map(|p| (*p.1).clone()).collect();
    let mut rng = rand::thread_rng();
    shuffled_cards.shuffle(&mut rng);
    for (entity, _) in poker_query.iter() {
        commands.entity(entity).despawn();
    }
    for c in shuffled_cards {
        commands.spawn((c, PokerCardStatus::OnTable));
    }
}

pub fn game_setup(mut commands: Commands, player_count: Res<MatchPlayerCount>) {
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                ..default()
            },
            OnGameScreen,
        ))
        .with_children(|parent| {
            place_header(parent, &player_count);

            place_stage(parent, &player_count);
        });
}

pub fn update_stage(poker_query: Query<(&PokerCard, &PokerCardStatus)>, mut deck_query: Query<(&mut Text, &DeckArea)>) {
    let mut avail_count = 0;
    let mut used_count = 0;

    for (_, status) in poker_query.iter() {
        match *status {
            PokerCardStatus::OnTable => avail_count += 1,
            // 只有真正弃入废牌堆的牌才计入「已弃牌」，手上的牌还在这一局里
            PokerCardStatus::Used => used_count += 1,
            _ => {},
        }
    }
    // 直接按基准文案重写，保证重复调用也是幂等的（重开时会再次执行）
    for (mut deck_text, area) in deck_query.iter_mut() {
        let (base, count) = match area {
            &DeckArea::AVAIL => (POKER_DECK_AVAILABLE_TEXT, avail_count),
            &DeckArea::USED => (POKER_USED_TEXT, used_count),
        };
        deck_text.sections[0].value = format!("{} {}", base, count);
    }
}

pub fn game_button_action(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor, &ButtonOnGamePage), (Changed<Interaction>, With<Button>)>,
    mut keyboard_input_writer: EventWriter<KeyboardInput>,
    game_screen: Query<Entity, With<OnGameScreen>>,
) {
    let mut game_screen_entity = None;
    game_screen.iter().any(|p| {
        game_screen_entity = Some(p);
        true
    });
    for (interaction, mut color, btn_tag) in &mut interaction_query {
        match (btn_tag, *interaction) {
            (ButtonOnGamePage::BackMenuButton, Interaction::Pressed) => {
                let simulated_key_event = KeyboardInput {
                    key_code: KeyCode::KeyB,
                    logical_key: Key::Character("B".into()),
                    state: ButtonState::Pressed,
                    window: game_screen_entity.unwrap(),
                };
                keyboard_input_writer.send(simulated_key_event);
            },
            (ButtonOnGamePage::BackMenuButton, Interaction::Hovered) => {
                *color = DARK_BLUE.into();
            },
            (ButtonOnGamePage::BackMenuButton, Interaction::None) => {
                *color = LIGHT_BLUE.into();
            },
            (ButtonOnGamePage::ExitGameButton, Interaction::Hovered) => {
                *color = DARK_GREY.into();
            },
            (ButtonOnGamePage::ExitGameButton, Interaction::Pressed) => {
                let simulated_key_event = KeyboardInput {
                    key_code: KeyCode::KeyQ,
                    logical_key: Key::Character("Q".into()),
                    state: ButtonState::Pressed,
                    window: game_screen_entity.unwrap(),
                };
                keyboard_input_writer.send(simulated_key_event);
            },
            (ButtonOnGamePage::ExitGameButton, Interaction::None) => {
                *color = LIGHT_GRAY.into();
            },
            (ButtonOnGamePage::DealPokerButton, Interaction::None) => {
                *color = Color::NONE.into();
            },
            (ButtonOnGamePage::DealPokerButton, Interaction::Hovered) => {
                *color = LIGHT_SEA_GREEN.into();
            },
            (ButtonOnGamePage::DealPokerButton, Interaction::Pressed) => {
                *color = DARK_SEA_GREEN.into();
                let simulated_key_event = KeyboardInput {
                    key_code: KeyCode::KeyN,
                    logical_key: Key::Character("N".into()),
                    state: ButtonState::Pressed,
                    window: game_screen_entity.unwrap(),
                };
                keyboard_input_writer.send(simulated_key_event);
            },
            (ButtonOnGamePage::StopDealingButton, Interaction::Pressed) => {
                *color = DARK_GRAY.into();
                let simulated_key_event = KeyboardInput {
                    key_code: KeyCode::KeyJ,
                    logical_key: Key::Character("J".into()),
                    state: ButtonState::Pressed,
                    window: game_screen_entity.unwrap(),
                };
                keyboard_input_writer.send(simulated_key_event);
            },
            (ButtonOnGamePage::StopDealingButton, Interaction::Hovered) => {
                *color = LIGHT_GRAY.into();
            },
            (ButtonOnGamePage::StopDealingButton, Interaction::None) => {
                *color = GRAY.into();
            },
            _ => {},
        }
    }
}

pub fn game_key_input(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    button_query: Query<(&mut BackgroundColor, &ButtonOnGamePage), With<Button>>,
    mut app_exit_events: EventWriter<AppExit>,
    mut app_state: ResMut<NextState<AppState>>,
    mut game_state: ResMut<NextState<MatchState>>,
    current_state: Res<State<MatchState>>,
    current_app_state: Res<State<AppState>>,
    mut stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
    hand_query: Query<(&PokerCard, &PokerCardStatus)>,
    skip_query: Query<&SkipTurn>,
) {
    // 只有轮到自己（SouthTurn）且自己还没停牌时才响应要牌/停牌。
    // 没有这道守卫，就能在别人的回合里按 N 抢牌，把「最多 5 张」和
    // 「按 J 停牌」的承诺一起破坏掉。
    let in_game = *current_app_state.get() == AppState::Game;
    let my_turn = *current_state.get() == MatchState::SouthTurn;
    let already_stopped = skip_query.iter().any(|t| t.0 == MatchState::DealingSouth);
    let can_act = in_game && my_turn && !already_stopped;

    if keyboard_input.just_pressed(KeyCode::KeyB) {
        set_button_color(ButtonOnGamePage::BackMenuButton, DARK_BLUE.into(), button_query);
    } else if keyboard_input.just_released(KeyCode::KeyB) {
        app_state.set(AppState::Menu);
    } else if keyboard_input.just_pressed(KeyCode::KeyQ) {
        app_exit_events.send(AppExit::Success);
    } else if keyboard_input.just_pressed(KeyCode::KeyN) {
        if can_act {
            set_button_color(ButtonOnGamePage::DealPokerButton, LIGHT_SEA_GREEN.into(), button_query);
            game_state.set(MatchState::DealingSouth);
        }
    } else if keyboard_input.just_released(KeyCode::KeyN) {
        set_button_color(ButtonOnGamePage::DealPokerButton, Color::NONE.into(), button_query);
    } else if keyboard_input.just_pressed(KeyCode::KeyJ) {
        if can_act {
            // 至少要一张牌才能停：一张牌都不拿就是 0 点，点数最小会直接赢
            let hand = collect_hand(&hand_query, MatchState::DealingSouth);
            if !hand.is_empty() {
                let point = hand_point(&hand);
                record_finish(
                    &mut commands,
                    &mut stop_order,
                    &finish_query,
                    MatchState::DealingSouth,
                    point,
                    hand.len(),
                );
                commands.spawn(SkipTurn(MatchState::DealingSouth));
                // 玩家停牌后交给下一家。刚 spawn 的标记这一帧还读不到，手动补上。
                let mut skipped = skip_flags(skip_query.iter().map(|t| &t.0));
                skipped[PLAYER_SEAT_INDEX] = true;
                match next_active_seat(MatchState::DealingSouth, &skipped) {
                    Some(MatchState::DealingSouth) => game_state.set(MatchState::SouthTurn),
                    Some(seat) => game_state.set(seat),
                    None => game_state.set(MatchState::Ended),
                }
            }
        }
    } else if keyboard_input.just_pressed(KeyCode::KeyR) {
        game_state.set(MatchState::Idle);
    }
}

/// 取出某位玩家手上的牌
fn collect_hand<'a>(hand_query: &'a Query<(&PokerCard, &PokerCardStatus)>, owner: MatchState) -> Vec<&'a PokerCard> {
    hand_query
        .iter()
        .filter_map(|(card, status)| match status {
            PokerCardStatus::OnHand(seat) if *seat == owner => Some(card),
            _ => None,
        })
        .collect()
}

/// 记录一位玩家在本轮的结果（主动停牌 / 爆点 / 拿满 5 张时调用）。
///
/// `stop_order` 用来裁决「点数相同且都不是庄家时，率先到达这个点数的人赢」。
fn record_finish(
    commands: &mut Commands,
    stop_order: &mut ResMut<StopOrderCounter>,
    finish_query: &Query<&PlayerFinish>,
    seat: MatchState,
    point: f32,
    card_count: usize,
) {
    // 同一个人只记录一次
    if finish_query.iter().any(|f| f.seat == seat) {
        return;
    }
    stop_order.next += 1;
    commands.spawn(PlayerFinish {
        seat,
        score: SeatScore { point, card_count, busted: is_bust(point), stop_order: stop_order.next },
    });
}

fn set_button_color(
    target_btn: ButtonOnGamePage,
    bg_color: Color,
    mut button_query: Query<(&mut BackgroundColor, &ButtonOnGamePage), With<Button>>,
) {
    button_query.iter_mut().filter(|b| *b.1 == target_btn).any(|mut c| {
        *c.0 = bg_color.into();
        true
    });
}

fn show_poker_for_player(
    mut commands: Commands,
    player: MatchState,
    card: &PokerCard,
    mut deal_state: ResMut<NextState<DealPokerInMatch>>,
) {
    match player {
        MatchState::DealingSouth | MatchState::EastTurn | MatchState::NorthTurn | MatchState::WestTurn => {
            deal_state.set(DealPokerInMatch::Deal);
            commands.spawn((card.clone(), DealingPokerRecord));
        },
        _ => panic!("error input in `show_poker_for_player`"),
    }
}

pub fn display_pokers(
    mut commands: Commands,
    mut deal_state: ResMut<NextState<DealPokerInMatch>>,
    game_state: ResMut<State<MatchState>>,
    mut dealing_query: Query<(Entity, &PokerCard, &DealingPokerRecord)>,
    mut type_text_query: Query<(&mut Text, &SinglePokerAreaSlot, &PokerCardTypeSlotWithIndex), Without<PokerCardRankSlotWithIndex>>,
    mut rank_text_query: Query<(&mut Text, &SinglePokerAreaSlot, &PokerCardRankSlotWithIndex), Without<PokerCardTypeSlotWithIndex>>,
    mut player_point_query: Query<
        (&mut Text, &PlayerPointShown),
        (Without<PokerCardTypeSlotWithIndex>, Without<PokerCardRankSlotWithIndex>),
    >,
    hand_cards_query: Query<(&PokerCard, &PokerCardStatus)>,
    finish_query: Query<&PlayerFinish>,
    mut stop_order: ResMut<StopOrderCounter>,
) {
    let state = *game_state.get();

    // 取出本次要展示的牌，并销毁中转实体
    let mut card = None;
    for (e, p, _) in dealing_query.iter_mut() {
        card = Some(p.clone());
        commands.entity(e).despawn();
        break;
    }
    let Some(card) = card else {
        // 没有待展示的牌（例如手牌已满被跳过）：直接推进轮转，不要卡死
        deal_state.set(DealPokerInMatch::End);
        return;
    };

    // 当前玩家的手牌直接由牌面数据统计，不再从 UI 文本反推
    let mut hand: Vec<&PokerCard> = Vec::new();
    for (c, status) in hand_cards_query.iter() {
        if let PokerCardStatus::OnHand(owner) = *status {
            if owner == state {
                hand.push(c);
            }
        }
    }
    let card_count = hand.len();
    let point = hand_point(&hand);

    // 牌面与点数写入同一个卡槽序号，避免两张文本落到不同槽位
    let slot_index = slot_index_for(card_count);
    for (mut node, slot, type_index) in type_text_query.iter_mut() {
        if slot.0 == state && type_index.0 == slot_index {
            node.sections[0].value = generate_type_text(&card.suite);
        }
    }
    for (mut node, slot, rank_index) in rank_text_query.iter_mut() {
        if slot.0 == state && rank_index.0 == slot_index {
            node.sections[0].value = card.rank.rank.to_string();
        }
    }

    // 显示当前牌手的牌数和点数。牌数最多5张，点数不能超过10点半
    for (mut point_text, player) in player_point_query.iter_mut() {
        if player.0 == state {
            point_text.sections[0].value = point.to_string();
        }
    }

    let stop = if is_full(card_count) {
        // 已拿满 5 张，停止要牌
        true
    } else if is_bust(point) {
        // 超过十点半，爆点，直接判负并结束这一轮
        true
    } else if state == MatchState::DealingSouth {
        // 玩家自己：由按键决定何时停牌
        false
    } else {
        bot_should_stop(&hand, point)
    };

    if stop {
        record_finish(&mut commands, &mut stop_order, &finish_query, state, point, card_count);
        commands.spawn(SkipTurn(state));
    }
    deal_state.set(DealPokerInMatch::End); // 结束发牌
}

/// 机器人的停牌策略。
///
/// 「点数大者赢」时：点数达到 8 就不再要牌——点数越高，再要一张牌爆掉的
/// 概率越大（8 点时约有四成概率直接爆到 11 点以上），不划算。
/// 「点数小者赢」时则只取 1 张牌就停（多拿只会让点数更大）。
fn bot_should_stop(hand: &[&PokerCard], point: f32) -> bool {
    if HIGHER_POINT_WINS {
        point >= BOT_STOP_POINT
    } else {
        hand.len() >= 1
    }
}

fn generate_type_text(suite: &CardType) -> String {
    match suite.suite {
        PokerSuiteEnum::Spade => "黑桃".to_string(),
        PokerSuiteEnum::Heart => "红桃".to_string(),
        PokerSuiteEnum::Diamond => "方片".to_string(),
        PokerSuiteEnum::Club => "梅花".to_string(),
        PokerSuiteEnum::Joker => "王牌".to_string(),
    }
}
pub fn next_player(
    commands: Commands,
    current_state: Res<State<MatchState>>,
    mut game_state: ResMut<NextState<MatchState>>,
    skip_turn_query: Query<&SkipTurn>,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
) {
    let current = *current_state.get();

    // 等玩家操作 / 等待开始 / 已结束：这几种状态不推进轮转
    match current {
        MatchState::Ended => {
            game_state.set(MatchState::Ended);
            return;
        },
        MatchState::SouthTurn | MatchState::Idle => {
            game_state.set(MatchState::SouthTurn);
            return;
        },
        _ => {},
    }

    let skipped = skip_flags(skip_turn_query.iter().map(|t| &t.0));
    // 全员停牌 → 本轮结束
    if skipped.iter().all(|s| *s) {
        game_state.set(MatchState::Ended);
        return;
    }

    // 关键：当某个座位是本轮唯一还没停牌的人时，轮转结果就是它自己。
    // Bevy 对「设置成当前状态」不会触发 OnEnter，发牌系统不会再次运行 → 永久卡死。
    if let Some(next) = next_active_seat(current, &skipped) {
        if next == current {
            if current == MatchState::DealingSouth {
                // 玩家座位：回到等待操作，让他自己决定继续要牌还是停牌，
                // 不能替他把牌自动发到 5 张。
                game_state.set(MatchState::SouthTurn);
            } else {
                // 机器人座位：直接再发一张，绕开状态机不变的问题。
                deal_single_poker(
                    commands,
                    poker_query,
                    deck_query,
                    deal_state,
                    game_state,
                    current,
                );
            }
            return;
        }
    }

    // 按轮转规则把回合交给下一个还没停牌的座位。
    // 注意：不能因为「其他人都停了」就判结束 —— 还没停牌的那一家
    // （比如手里还有牌、正在等玩家操作的自己）仍然要继续。
    advance_to_next_active(&mut game_state, &skip_turn_query, current);
}

/// 把回合交给下一个还没停牌的座位；全员停牌则本轮结束。
///
/// 所有「跳过 / 停牌」的路径都走这里，保证轮转规则只有一份，
/// 不会出现「其他三家都停了、玩家按 J 停牌」这种状态来回跳的死循环。
fn advance_to_next_active(
    game_state: &mut NextState<MatchState>,
    skip_turn_query: &Query<&SkipTurn>,
    from: MatchState,
) {
    let skipped = skip_flags(skip_turn_query.iter().map(|t| &t.0));
    match next_active_seat(from, &skipped) {
        // 玩家自己的座位用 SouthTurn 表示「等玩家操作」
        Some(MatchState::DealingSouth) => game_state.set(MatchState::SouthTurn),
        Some(seat) => game_state.set(seat),
        None => game_state.set(MatchState::Ended),
    }
}

pub fn deal_south(
    commands: Commands,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
) {
    deal_single_poker(commands, poker_query, deck_query, deal_state, game_state, MatchState::DealingSouth);
}

fn deal_single_poker(
    mut commands: Commands,
    mut poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    mut deal_state: ResMut<NextState<DealPokerInMatch>>,
    mut game_state: ResMut<NextState<MatchState>>,
    player: MatchState,
) {
    // 已经拿满 5 张就不再发牌。正常流程里上游（要牌守卫、满 5 张自动停牌）
    // 已经拦住了，这里是兜底：万一被触发，也要保证轮转能继续走下去，不能卡死。
    let mut held = 0usize;
    for (_, status) in poker_query.iter() {
        if let PokerCardStatus::OnHand(seat) = *status {
            if seat == player {
                held += 1;
            }
        }
    }
    if is_full(held) {
        commands.spawn(SkipTurn(player));
        deal_state.set(DealPokerInMatch::Deal);
        return;
    }

    for (card, mut status) in poker_query.iter_mut() {
        if *status != PokerCardStatus::OnTable {
            continue;
        }

        *status = PokerCardStatus::OnHand(player);
        update_deck_area(deck_query, true, -1);
        show_poker_for_player(commands, player, card, deal_state);

        return;
    }
    game_state.set(MatchState::Ended);
}

pub fn waiting_deal_south(mut game_state: ResMut<NextState<MatchState>>, skip_turn_query: Query<&SkipTurn>) {
    // 玩家已经停牌 → 按轮转规则把回合交给下一家；玩家没停牌就继续等操作
    let skipped = skip_flags(skip_turn_query.iter().map(|t| &t.0));
    if !skipped[PLAYER_SEAT_INDEX] {
        return;
    }
    match next_active_seat(MatchState::DealingSouth, &skipped) {
        Some(MatchState::DealingSouth) => game_state.set(MatchState::SouthTurn),
        Some(seat) => game_state.set(seat),
        None => game_state.set(MatchState::Ended),
    }
}

pub fn deal_east(
    commands: Commands,
    skip_turn_query: Query<&SkipTurn>,
    mut game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
) {
    let mut skip = false;
    for turn in skip_turn_query.iter() {
        if turn.0 == MatchState::EastTurn {
            skip = true;
            break;
        }
    }
    if !skip {
        deal_single_poker(commands, poker_query, deck_query, deal_state, game_state, MatchState::EastTurn);
        return;
    }

    // 该座位不参与本轮（不存在或已停牌），按轮转规则交给下一家
    advance_to_next_active(&mut game_state, &skip_turn_query, MatchState::EastTurn);
}

pub fn deal_north(
    commands: Commands,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    mut game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    skip_turn_query: Query<&SkipTurn>,
) {
    let mut skip = false;
    for turn in skip_turn_query.iter() {
        if turn.0 == MatchState::NorthTurn {
            skip = true;
            break;
        }
    }
    if !skip {
        deal_single_poker(commands, poker_query, deck_query, deal_state, game_state, MatchState::NorthTurn);
        return;
    }

    // 该座位已停牌，按轮转规则交给下一家
    advance_to_next_active(&mut game_state, &skip_turn_query, MatchState::NorthTurn);
}

pub fn deal_west(
    commands: Commands,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    mut game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    skip_turn_query: Query<&SkipTurn>,
    player_count: Res<MatchPlayerCount>,
) {
    let mut skip = false;
    for turn in skip_turn_query.iter() {
        if turn.0 == MatchState::WestTurn {
            skip = true;
            break;
        }
    }
    if !skip && *player_count.into_inner() == MatchPlayerCount::Three {
        deal_single_poker(commands, poker_query, deck_query, deal_state, game_state, MatchState::WestTurn);
        return;
    }

    // 该座位不参与本轮（不存在或已停牌），按轮转规则交给下一家
    advance_to_next_active(&mut game_state, &skip_turn_query, MatchState::WestTurn);
}

pub fn match_ended(
    mut poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    finish_query: Query<&PlayerFinish>,
    mut outcome: ResMut<MatchOutcome>,
) {
    // 汇总本轮结果：同一位玩家只保留最早的一条记录（跨系统同帧重复记录时去重），
    // 再按停牌先后排序。
    let mut finishes: Vec<(MatchState, SeatScore)> = Vec::new();
    for finish in finish_query.iter() {
        match finishes.iter_mut().find(|(seat, _)| *seat == finish.seat) {
            Some((_, existing)) => {
                if finish.score.stop_order < existing.stop_order {
                    *existing = finish.score;
                }
            },
            None => finishes.push((finish.seat, finish.score)),
        }
    }
    finishes.sort_by_key(|(_, score)| score.stop_order);

    let dealer_score = finishes.iter().find(|(seat, _)| *seat == DEALER_SEAT).map(|(_, score)| *score);
    let others: Vec<(MatchState, SeatScore)> =
        finishes.iter().filter(|(seat, _)| *seat != DEALER_SEAT).copied().collect();

    // 庄家要击败所有闲家才算庄家胜
    let winner = match dealer_score {
        Some(dealer) => judge_match(&dealer, &others),
        None => MatchWinner::Dealer,
    };
    outcome.winner = Some(winner);
    outcome.text = build_outcome_text(&finishes, winner);
    println!("MATCH ENDED: {}", outcome.text);

    let mut to_used = 0;
    for (_, mut status) in poker_query.iter_mut() {
        // 手上的牌全部弃入废牌堆。注意不能在遇到牌堆牌时提前 break，
        // 否则迭代顺序靠后的手牌永远不会被计入，弃牌数会漂移。
        if let PokerCardStatus::OnHand(_) = *status {
            *status = PokerCardStatus::Used;
            to_used += 1;
        }
    }
    if to_used > 0 {
        update_deck_area(deck_query, false, to_used);
    }
}

/// 把结算结果写到界面上的结果栏。
///
/// 单独拆一个系统，是为了避免和 `match_cleanup` 里的多个 `&mut Text` 查询
/// 撞在同一个系统里（Bevy 不允许两个可写的同一组件查询并存）。
pub fn show_match_result(outcome: Res<MatchOutcome>, mut result_text_query: Query<(&mut Text, &MatchResultShown)>) {
    for (mut text, _shown) in result_text_query.iter_mut() {
        text.sections[0].value = outcome.text.clone();
    }
}

/// 生成结算文本
fn build_outcome_text(finishes: &[(MatchState, SeatScore)], winner: MatchWinner) -> String {    let head = match winner {
        MatchWinner::Dealer => "庄家（你）胜".to_string(),
        MatchWinner::Seat(seat) => format!("{}胜", seat.short_name()),
    };
    let detail = finishes
        .iter()
        .map(|(seat, score)| {
            let tag = if *seat == DEALER_SEAT { "（庄家）" } else { "" };
            if score.busted {
                format!("{}{} {}点 爆点", seat.short_name(), tag, score.point)
            } else {
                format!("{}{} {}点 {}张", seat.short_name(), tag, score.point, score.card_count)
            }
        })
        .collect::<Vec<_>>()
        .join("　");
    format!("{head}｜{detail}")
}

/// 按对手数量生成「本局不参与」的座位标记。
///
/// 这类标记表示座位本身不存在，与玩家自己停牌产生的 `SkipTurn` 含义不同，
/// 因此必须按当前对手数重新生成，不能沿用上一局或菜单里留下的旧配置。
pub fn spawn_seat_skip_markers(commands: &mut Commands, player_count: &MatchPlayerCount) {
    match *player_count {
        // 1 个对手：跳过东、西（南北对战）
        MatchPlayerCount::One => {
            commands.spawn(SkipTurn(MatchState::EastTurn));
            commands.spawn(SkipTurn(MatchState::WestTurn));
        },
        // 2 个对手：跳过西（南东北对战）
        MatchPlayerCount::Two => {
            commands.spawn(SkipTurn(MatchState::WestTurn));
        },
        // 3 个对手：4 人对战，不跳过任何人
        MatchPlayerCount::Three => {},
    }
}

/// 清掉上一局的跳过标记与停牌记录，按当前对手数重建座位标记，并重置停牌序号。
///
/// `setup_match_seats`（进入对局）与 `match_cleanup`（按 R 重开）共用这一份逻辑，
/// 避免两处清理行为不一致（例如只清一处结算文本）。
fn clear_round_records(
    commands: &mut Commands,
    skip_turn_query: &Query<Entity, With<SkipTurn>>,
    finish_query: &Query<Entity, With<PlayerFinish>>,
    player_count: &MatchPlayerCount,
    stop_order: &mut StopOrderCounter,
) {
    for entity in skip_turn_query {
        commands.entity(entity).despawn();
    }
    for entity in finish_query {
        commands.entity(entity).despawn();
    }
    stop_order.next = 0;
    spawn_seat_skip_markers(commands, player_count);
}

/// 进入对局：清掉旧的跳过标记与结算记录，按当前对手数重建座位标记，
/// 并把状态机拉回「等玩家操作」——否则从菜单再次开局会停在上一局的 `Ended`，
/// 界面上留着上局结算文本、按键全部失效。
pub fn setup_match_seats(
    mut commands: Commands,
    skip_turn_query: Query<Entity, With<SkipTurn>>,
    finish_query: Query<Entity, With<PlayerFinish>>,
    player_count: Res<MatchPlayerCount>,
    mut stop_order: ResMut<StopOrderCounter>,
    mut outcome: ResMut<MatchOutcome>,
    mut game_state: ResMut<NextState<MatchState>>,
    mut deal_state: ResMut<NextState<DealPokerInMatch>>,
) {
    clear_round_records(
        &mut commands,
        &skip_turn_query,
        &finish_query,
        &player_count,
        &mut stop_order,
    );
    outcome.reset();
    // 上一局可能停在发牌中途，回到 End，避免吞掉下一次发牌
    deal_state.set(DealPokerInMatch::End);
    game_state.set(MatchState::SouthTurn);
}

pub fn match_cleanup(
    mut commands: Commands,
    mut game_state: ResMut<NextState<MatchState>>,
    mut poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    skip_turn_query: Query<Entity, With<SkipTurn>>,
    finish_query: Query<Entity, With<PlayerFinish>>,
    player_count: Res<MatchPlayerCount>,
    mut stop_order: ResMut<StopOrderCounter>,
    mut outcome: ResMut<MatchOutcome>,
    mut type_text_query: Query<
        (&mut Text, &SinglePokerAreaSlot, &PokerCardTypeSlotWithIndex),
        Without<PokerCardRankSlotWithIndex>,
    >,
    mut rank_text_query: Query<
        (&mut Text, &SinglePokerAreaSlot, &PokerCardRankSlotWithIndex),
        (Without<PokerCardTypeSlotWithIndex>,),
    >,
    mut player_point_query: Query<
        (&mut Text, &PlayerPointShown),
        (Without<PokerCardTypeSlotWithIndex>, Without<PokerCardRankSlotWithIndex>),
    >,
) {
    // 重新开始：清掉上一局的跳过标记与结算记录，并按当前对手数重建座位标记
    clear_round_records(
        &mut commands,
        &skip_turn_query,
        &finish_query,
        &player_count,
        &mut stop_order,
    );
    outcome.reset();

    // 所有牌回到牌堆，手牌与废牌都不再残留
    for (_, mut status) in poker_query.iter_mut() {
        *status = PokerCardStatus::OnTable;
    }

    // 清空各玩家的卡槽
    for (mut node, _slot, _type_flag) in type_text_query.iter_mut() {
        node.sections[0].value = POKER_EMPTY_SLOT_TEXT.parse().unwrap();
    }
    for (mut node, _slot, _rank) in rank_text_query.iter_mut() {
        node.sections[0].value = BLANK_STRING.parse().unwrap();
    }
    // 清空各玩家的总点数
    for (mut node, _player) in player_point_query.iter_mut() {
        node.sections[0].value = BLANK_STRING.parse().unwrap();
    }

    game_state.set(MatchState::SouthTurn);
}

fn update_deck_area(mut deck_query: Query<(&mut Text, &DeckArea)>, deck_flag: bool, adder: i32) {
    for (mut deck_text, area_flag) in deck_query.iter_mut() {
        if (*area_flag == DeckArea::USED) == deck_flag {
            continue;
        }
        let text = &deck_text.sections[0].value;
        let current_count: i32 = text.split_whitespace().last().unwrap_or("0").parse().unwrap_or(0);
        let new_count = current_count + adder;
        deck_text.sections[0].value = format!("{} {}", text.trim_end_matches(char::is_numeric).trim(), new_count);

        break;
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;

    use super::*;

    /// 只注册 display_pokers 的最小 App，用来验证「点数来自牌面数据」这条链路
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<MatchState>()
            .init_state::<DealPokerInMatch>()
            .init_resource::<StopOrderCounter>()
            .init_resource::<MatchOutcome>()
            .add_systems(OnEnter(DealPokerInMatch::Deal), display_pokers);
        app
    }

    /// 生成某位玩家的 5 个卡槽，返回 (类型槽, 点数槽) 的实体
    fn spawn_slots(app: &mut App, owner: MatchState) -> (Vec<Entity>, Vec<Entity>) {
        let world = app.world_mut();
        let mut type_slots = Vec::new();
        let mut rank_slots = Vec::new();
        for index in 1..=5 {
            type_slots.push(
                world
                    .spawn((
                        Text::from_section(POKER_EMPTY_SLOT_TEXT, TextStyle::default()),
                        PokerCardTypeSlotWithIndex(index),
                        SinglePokerAreaSlot(owner),
                    ))
                    .id(),
            );
            rank_slots.push(
                world
                    .spawn((
                        Text::from_section(BLANK_STRING, TextStyle::default()),
                        PokerCardRankSlotWithIndex(index),
                        SinglePokerAreaSlot(owner),
                    ))
                    .id(),
            );
        }
        (type_slots, rank_slots)
    }

    /// 把牌放到指定玩家手上，并让最后一张牌进入待展示状态
    fn build_hand(app: &mut App, owner: MatchState, ranks: &[i8]) {
        let world = app.world_mut();
        for &rank in ranks {
            let card = PokerCard::new(rank, PokerSuiteEnum::Spade);
            world.spawn((card, PokerCardStatus::OnHand(owner)));
        }
        if let Some(&last) = ranks.last() {
            let card = PokerCard::new(last, PokerSuiteEnum::Spade);
            world.spawn((card, DealingPokerRecord));
        }
    }

    /// 依次切到玩家回合与发牌状态，触发 display_pokers
    fn run_display(app: &mut App) {
        app.world_mut().resource_mut::<NextState<MatchState>>().set(MatchState::DealingSouth);
        app.update();
        app.world_mut().resource_mut::<NextState<DealPokerInMatch>>().set(DealPokerInMatch::Deal);
        app.update();
    }

    fn text_of(app: &mut App, entity: Entity) -> String {
        app.world().entity(entity).get::<Text>().map(|t| t.sections[0].value.clone()).unwrap_or_default()
    }

    fn skip_count(app: &mut App) -> usize {
        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<SkipTurn>>();
        query.iter(&*world).count()
    }

    #[test]
    fn ten_card_counts_as_half_point() {
        let mut app = test_app();
        let (type_slots, rank_slots) = spawn_slots(&mut app, MatchState::DealingSouth);
        let point_entity = app
            .world_mut()
            .spawn((Text::from_section(BLANK_STRING, TextStyle::default()), PlayerPointShown(MatchState::DealingSouth)))
            .id();

        build_hand(&mut app, MatchState::DealingSouth, &[10]);
        run_display(&mut app);

        assert_eq!(text_of(&mut app, rank_slots[0]), "10", "10 点牌应写入第一个卡槽");
        assert_eq!(text_of(&mut app, type_slots[0]), "黑桃", "牌面与点数应落在同一个卡槽");
        assert_eq!(text_of(&mut app, point_entity), "0.5", "10 点牌应按半点计入");
    }

    #[test]
    fn new_card_goes_to_the_slot_after_existing_cards() {
        let mut app = test_app();
        let (_type_slots, rank_slots) = spawn_slots(&mut app, MatchState::DealingSouth);

        // 手上已有 2 张牌，新牌应落在第 3 个卡槽
        build_hand(&mut app, MatchState::DealingSouth, &[3, 4, 7]);
        run_display(&mut app);

        assert_eq!(text_of(&mut app, rank_slots[2]), "7");
        assert_eq!(text_of(&mut app, rank_slots[0]), "", "前面未轮到的卡槽不应被写入");
        assert_eq!(text_of(&mut app, rank_slots[1]), "");
    }

    #[test]
    fn exactly_ten_and_half_is_not_a_bust() {
        let mut app = test_app();
        spawn_slots(&mut app, MatchState::DealingSouth);
        let point_entity = app
            .world_mut()
            .spawn((Text::from_section(BLANK_STRING, TextStyle::default()), PlayerPointShown(MatchState::DealingSouth)))
            .id();

        // 9 + 1 + 0.5 = 10.5，正好十点半
        build_hand(&mut app, MatchState::DealingSouth, &[9, 1, 10]);
        run_display(&mut app);

        assert_eq!(text_of(&mut app, point_entity), "10.5");
        assert_eq!(skip_count(&mut app), 0, "正好十点半不应判爆点");
    }

    #[test]
    fn over_ten_and_half_is_a_bust() {
        let mut app = test_app();
        spawn_slots(&mut app, MatchState::DealingSouth);

        // 9 + 1 + 0.5 + 0.5 = 11，超过十点半
        build_hand(&mut app, MatchState::DealingSouth, &[9, 1, 10, 10]);
        run_display(&mut app);

        assert_eq!(skip_count(&mut app), 1, "超过十点半应强制停牌");
    }

    #[test]
    fn five_cards_stops_the_turn() {
        let mut app = test_app();
        let (_type_slots, rank_slots) = spawn_slots(&mut app, MatchState::DealingSouth);

        build_hand(&mut app, MatchState::DealingSouth, &[1, 2, 3, 4, 5]);
        run_display(&mut app);

        assert_eq!(text_of(&mut app, rank_slots[4]), "5");
        assert_eq!(skip_count(&mut app), 1, "拿满 5 张应停止要牌");
    }
}
