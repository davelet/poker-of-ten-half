use core::panic;

use bevy::{prelude::*, ui::Pressed};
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
            Node {
                width: percent(100.0),
                height: percent(100.0),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            OnGameScreen,
        ))
        .with_children(|parent| {
            place_header(parent, &player_count);

            place_stage(parent, &player_count);
        });
}

pub fn update_stage(
    poker_query: Query<(&PokerCard, &PokerCardStatus)>,
    mut deck_count: ResMut<DeckCount>,
    mut deck_query: Query<(&mut Text, &DeckArea)>,
) {
    let mut avail_count = 0usize;
    let mut used_count = 0usize;

    for (_, status) in poker_query.iter() {
        match *status {
            PokerCardStatus::OnTable => avail_count += 1,
            // 只有真正弃入废牌堆的牌才计入「已弃牌」，手上的牌还在这一局里
            PokerCardStatus::Used => used_count += 1,
            _ => {},
        }
    }
    // 权威来源是牌的实体状态；这里全量重算，保证重复调用幂等（重开时会再次执行）
    deck_count.sync(avail_count, used_count);
    write_deck_labels(&mut deck_query, &deck_count);
}

/// 把 `DeckCount` 写进牌堆/废牌堆文案。文案只做展示，数字永远来自资源。
fn write_deck_labels(deck_query: &mut Query<(&mut Text, &DeckArea)>, deck_count: &DeckCount) {
    for (mut deck_text, area) in deck_query.iter_mut() {
        let (base, count) = match area {
            &DeckArea::AVAIL => (POKER_DECK_AVAILABLE_TEXT, deck_count.avail),
            &DeckArea::USED => (POKER_USED_TEXT, deck_count.used),
        };
        **deck_text = format!("{} {}", base, count);
    }
}

/// 鼠标点击游戏内按钮 → 产出 `GameCommand`
pub fn game_button_clicks(
    query: Query<(&ButtonOnGamePage, &Pressed), Added<Pressed>>,
    mut commands_writer: MessageWriter<GameCommand>,
) {
    for (btn_tag, _pressed) in &query {
        let command = match btn_tag {
            ButtonOnGamePage::BackMenuButton => GameCommand::BackToMenu,
            ButtonOnGamePage::ExitGameButton => GameCommand::ExitApp,
            ButtonOnGamePage::RenewGameButton => GameCommand::Restart,
            ButtonOnGamePage::DealPokerButton => GameCommand::DrawCard,
            ButtonOnGamePage::StopDealingButton => GameCommand::StopDealing,
        };
        commands_writer.write(command);
    }
}

/// 键盘按键 → 产出 `GameCommand`。B 返回 / Q 退出 / N 要牌 / J 停牌 / R 重开
pub fn game_key_input(keyboard_input: Res<ButtonInput<KeyCode>>, mut commands_writer: MessageWriter<GameCommand>) {
    if keyboard_input.just_pressed(KeyCode::KeyB) {
        commands_writer.write(GameCommand::BackToMenu);
    }
    if keyboard_input.just_pressed(KeyCode::KeyQ) {
        commands_writer.write(GameCommand::ExitApp);
    }
    if keyboard_input.just_pressed(KeyCode::KeyN) {
        commands_writer.write(GameCommand::DrawCard);
    }
    if keyboard_input.just_pressed(KeyCode::KeyJ) {
        commands_writer.write(GameCommand::StopDealing);
    }
    if keyboard_input.just_pressed(KeyCode::KeyR) {
        commands_writer.write(GameCommand::Restart);
    }
}

/// 游戏内命令的唯一处理点：按钮点击与按键在这里汇成同一套规则推进。
pub fn handle_game_command(
    mut commands: Commands,
    mut command_reader: MessageReader<GameCommand>,
    mut app_exit_events: MessageWriter<AppExit>,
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

    // 同一帧内按钮与键盘可能同时触发同一条命令；处理一条就停，避免重复结算。
    let mut consumed = false;

    for command in command_reader.read() {
        if consumed {
            break;
        }
        match command {
            GameCommand::ExitApp => {
                app_exit_events.write(AppExit::Success);
                consumed = true;
            },
            GameCommand::BackToMenu => {
                app_state.set(AppState::Menu);
                consumed = true;
            },
            GameCommand::Restart => {
                game_state.set_if_different(MatchState::Idle);
                consumed = true;
            },
            GameCommand::DrawCard => {
                if can_act {
                    game_state.set_if_different(MatchState::DealingSouth);
                }
                consumed = true;
            },
            GameCommand::StopDealing => {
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
                            Some(MatchState::DealingSouth) => game_state.set_if_different(MatchState::SouthTurn),
                            Some(seat) => game_state.set(seat),
                            None => game_state.set_if_different(MatchState::Ended),
                        }
                    }
                }
                consumed = true;
            },
            // 其余命令只在菜单内生效
            GameCommand::StartGame | GameCommand::NextOpponentCount => {},
        }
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

fn show_poker_for_player(
    mut commands: Commands,
    player: MatchState,
    card: &PokerCard,
    mut deal_state: ResMut<NextState<DealPokerInMatch>>,
) {
    match player {
        MatchState::DealingSouth | MatchState::EastTurn | MatchState::NorthTurn | MatchState::WestTurn => {
            deal_state.set_if_different(DealPokerInMatch::Deal);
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
        deal_state.set_if_different(DealPokerInMatch::End);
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
            **node = generate_type_text(&card.suite);
        }
    }
    for (mut node, slot, rank_index) in rank_text_query.iter_mut() {
        if slot.0 == state && rank_index.0 == slot_index {
            **node = card.rank.rank.to_string();
        }
    }

    // 显示当前牌手的牌数和点数。牌数最多5张，点数不能超过10点半
    for (mut point_text, player) in player_point_query.iter_mut() {
        if player.0 == state {
            **point_text = point.to_string();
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
    deal_state.set_if_different(DealPokerInMatch::End); // 结束发牌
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
    deck_count: ResMut<DeckCount>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
) {
    let current = *current_state.get();

    // 等玩家操作 / 等待开始 / 已结束：这几种状态不推进轮转
    match current {
        MatchState::Ended => {
            game_state.set_if_different(MatchState::Ended);
            return;
        },
        MatchState::SouthTurn | MatchState::Idle => {
            game_state.set_if_different(MatchState::SouthTurn);
            return;
        },
        _ => {},
    }

    let skipped = skip_flags(skip_turn_query.iter().map(|t| &t.0));
    // 全员停牌 → 本轮结束
    if skipped.iter().all(|s| *s) {
        game_state.set_if_different(MatchState::Ended);
        return;
    }

    // 关键：当某个座位是本轮唯一还没停牌的人时，轮转结果就是它自己。
    // Bevy 对「设置成当前状态」不会触发 OnEnter，发牌系统不会再次运行 → 永久卡死。
    if let Some(next) = next_active_seat(current, &skipped) {
        if next == current {
            if current == MatchState::DealingSouth {
                // 玩家座位：回到等待操作，让他自己决定继续要牌还是停牌，
                // 不能替他把牌自动发到 5 张。
                game_state.set_if_different(MatchState::SouthTurn);
            } else {
                // 机器人座位：直接再发一张，绕开状态机不变的问题。
                deal_single_poker(
                    commands,
                    poker_query,
                    deck_query,
                    deck_count,
                    deal_state,
                    game_state,
                    stop_order,
                    finish_query,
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
        Some(MatchState::DealingSouth) => game_state.set_if_different(MatchState::SouthTurn),
        Some(seat) => game_state.set(seat),
        None => game_state.set_if_different(MatchState::Ended),
    }
}

pub fn deal_south(
    commands: Commands,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    deck_count: ResMut<DeckCount>,
    game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
) {
    deal_single_poker(
        commands,
        poker_query,
        deck_query,
        deck_count,
        deal_state,
        game_state,
        stop_order,
        finish_query,
        MatchState::DealingSouth,
    );
}

fn deal_single_poker(
    mut commands: Commands,
    mut poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    mut deck_query: Query<(&mut Text, &DeckArea)>,
    mut deck_count: ResMut<DeckCount>,
    mut deal_state: ResMut<NextState<DealPokerInMatch>>,
    mut game_state: ResMut<NextState<MatchState>>,
    mut stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
    player: MatchState,
) {
    // 先统计当前手牌，满手 / 空牌堆这两条兜底路径都要按真实点数补记成绩，
    // 否则结算里会漏掉该座位，出现「闲家 10.5 仍输给没成绩的庄家」。
    let (point, held) = hand_score_of(&poker_query, player);

    // 已经拿满 5 张就不再发牌。正常流程里上游（要牌守卫、满 5 张自动停牌）
    // 已经拦住了，这里是兜底：记成绩 + 跳过，保证轮转能继续走下去，不能卡死。
    if is_full(held) {
        record_finish(
            &mut commands,
            &mut stop_order,
            &finish_query,
            player,
            point,
            held,
        );
        commands.spawn(SkipTurn(player));
        deal_state.set_if_different(DealPokerInMatch::Deal);
        return;
    }

    for (card, mut status) in poker_query.iter_mut() {
        if *status != PokerCardStatus::OnTable {
            continue;
        }

        *status = PokerCardStatus::OnHand(player);
        deck_count.take_one();
        write_deck_labels(&mut deck_query, &deck_count);
        show_poker_for_player(commands, player, card, deal_state);

        return;
    }

    // 牌堆发空：用现有手牌补记成绩（0 张也记，保证每个参与座位都有结果），然后结束本轮。
    record_finish(
        &mut commands,
        &mut stop_order,
        &finish_query,
        player,
        point,
        held,
    );
    commands.spawn(SkipTurn(player));
    game_state.set_if_different(MatchState::Ended);
}

pub fn waiting_deal_south(mut game_state: ResMut<NextState<MatchState>>, skip_turn_query: Query<&SkipTurn>) {
    // 玩家已经停牌 → 按轮转规则把回合交给下一家；玩家没停牌就继续等操作
    let skipped = skip_flags(skip_turn_query.iter().map(|t| &t.0));
    if !skipped[PLAYER_SEAT_INDEX] {
        return;
    }
    match next_active_seat(MatchState::DealingSouth, &skipped) {
        Some(MatchState::DealingSouth) => game_state.set_if_different(MatchState::SouthTurn),
        Some(seat) => game_state.set(seat),
        None => game_state.set_if_different(MatchState::Ended),
    }
}

pub fn deal_east(
    commands: Commands,
    skip_turn_query: Query<&SkipTurn>,
    mut game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    deck_count: ResMut<DeckCount>,
    stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
) {
    let mut skip = false;
    for turn in skip_turn_query.iter() {
        if turn.0 == MatchState::EastTurn {
            skip = true;
            break;
        }
    }
    if !skip {
        deal_single_poker(
            commands,
            poker_query,
            deck_query,
            deck_count,
            deal_state,
            game_state,
            stop_order,
            finish_query,
            MatchState::EastTurn,
        );
        return;
    }

    // 该座位不参与本轮（不存在或已停牌），按轮转规则交给下一家
    advance_to_next_active(&mut game_state, &skip_turn_query, MatchState::EastTurn);
}

pub fn deal_north(
    commands: Commands,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    deck_count: ResMut<DeckCount>,
    mut game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    skip_turn_query: Query<&SkipTurn>,
    stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
) {
    let mut skip = false;
    for turn in skip_turn_query.iter() {
        if turn.0 == MatchState::NorthTurn {
            skip = true;
            break;
        }
    }
    if !skip {
        deal_single_poker(
            commands,
            poker_query,
            deck_query,
            deck_count,
            deal_state,
            game_state,
            stop_order,
            finish_query,
            MatchState::NorthTurn,
        );
        return;
    }

    // 该座位已停牌，按轮转规则交给下一家
    advance_to_next_active(&mut game_state, &skip_turn_query, MatchState::NorthTurn);
}

pub fn deal_west(
    commands: Commands,
    poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    deck_query: Query<(&mut Text, &DeckArea)>,
    deck_count: ResMut<DeckCount>,
    mut game_state: ResMut<NextState<MatchState>>,
    deal_state: ResMut<NextState<DealPokerInMatch>>,
    skip_turn_query: Query<&SkipTurn>,
    stop_order: ResMut<StopOrderCounter>,
    finish_query: Query<&PlayerFinish>,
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
        deal_single_poker(
            commands,
            poker_query,
            deck_query,
            deck_count,
            deal_state,
            game_state,
            stop_order,
            finish_query,
            MatchState::WestTurn,
        );
        return;
    }

    // 该座位不参与本轮（不存在或已停牌），按轮转规则交给下一家
    advance_to_next_active(&mut game_state, &skip_turn_query, MatchState::WestTurn);
}

/// 统计某座位当前手牌的点数与张数。
///
/// 查询含 `&mut PokerCardStatus` 时也能只读遍历（发牌系统同帧要先算点再改状态）。
fn hand_score_of(hand_query: &Query<(&PokerCard, &mut PokerCardStatus)>, seat: MatchState) -> (f32, usize) {
    let mut point = 0.0f32;
    let mut count = 0usize;
    for (card, status) in hand_query.iter() {
        if let PokerCardStatus::OnHand(owner) = *status {
            if owner == seat {
                point += card.point.point_type.point();
                count += 1;
            }
        }
    }
    (point, count)
}

pub fn match_ended(
    mut commands: Commands,
    mut poker_query: Query<(&PokerCard, &mut PokerCardStatus)>,
    mut deck_query: Query<(&mut Text, &DeckArea)>,
    mut deck_count: ResMut<DeckCount>,
    finish_query: Query<&PlayerFinish>,
    skip_query: Query<&SkipTurn>,
    mut stop_order: ResMut<StopOrderCounter>,
    mut outcome: ResMut<MatchOutcome>,
    mut beans: ResMut<SeatBeans>,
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

    // 兜底：参与本局、仍拿着牌却没留下成绩的座位，按当前手牌补记。
    // 否则「庄家还没记成绩就 Ended」会直接判庄家胜，闲家白赢。
    // 未参与的座位（1/2 个对手时的空位）从开局就带 SkipTurn 且从未摸牌，跳过。
    for seat in SEAT_ORDER {
        if finishes.iter().any(|(s, _)| *s == seat) {
            continue;
        }
        let (point, count) = hand_score_of(&poker_query, seat);
        let never_played = count == 0 && skip_query.iter().any(|t| t.0 == seat);
        if never_played {
            continue;
        }
        record_finish(&mut commands, &mut stop_order, &finish_query, seat, point, count);
        finishes.push((
            seat,
            SeatScore {
                point,
                card_count: count,
                busted: is_bust(point),
                stop_order: stop_order.next,
            },
        ));
    }
    finishes.sort_by_key(|(_, score)| score.stop_order);

    let dealer_score = finishes.iter().find(|(seat, _)| *seat == DEALER_SEAT).map(|(_, score)| *score);
    let others: Vec<(MatchState, SeatScore)> =
        finishes.iter().filter(|(seat, _)| *seat != DEALER_SEAT).copied().collect();

    // 庄家要击败所有闲家才算庄家胜。
    // 庄家没有成绩时不再无条件判庄家胜——按 0 点 0 张参与比较，闲家可正常获胜。
    let dealer = dealer_score.unwrap_or(SeatScore {
        point: 0.0,
        card_count: 0,
        busted: false,
        stop_order: u64::MAX,
    });
    let winner = judge_match(&dealer, &others);

    // 豆子结算：庄家与每个闲家单独对赌一注，跨轮累计
    let deltas = bean_deltas(&dealer, &others);
    beans.apply(&deltas);

    outcome.winner = Some(winner);
    outcome.text = build_outcome_text(&finishes, winner, &deltas);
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
        deck_count.discard(to_used);
        write_deck_labels(&mut deck_query, &deck_count);
    }
}

/// 把结算结果写到界面上的结果栏。
///
/// 单独拆一个系统，是为了避免和 `match_cleanup` 里的多个 `&mut Text` 查询
/// 撞在同一个系统里（Bevy 不允许两个可写的同一组件查询并存）。
pub fn show_match_result(outcome: Res<MatchOutcome>, mut result_text_query: Query<(&mut Text, &MatchResultShown)>) {
    for (mut text, _shown) in result_text_query.iter_mut() {
        **text = outcome.text.clone();
    }
}

/// 刷新每位玩家面板上的豆子数（`SeatBeans` 变化后触发）。
pub fn show_seat_beans(beans: Res<SeatBeans>, mut coin_text_query: Query<(&mut Text, &PlayerCoinShown)>) {
    for (mut node, shown) in coin_text_query.iter_mut() {
        **node = format!("{}{}", PLAYER_BEANS_TEXT, beans.of(shown.0));
    }
}

/// 生成结算文本（附各家本轮豆子变动）
fn build_outcome_text(
    finishes: &[(MatchState, SeatScore)],
    winner: MatchWinner,
    deltas: &[i32; SEAT_ORDER.len()],
) -> String {
    let head = match winner {
        MatchWinner::Dealer => "庄家（你）胜".to_string(),
        MatchWinner::Seat(seat) => format!("{}胜", seat.short_name()),
    };
    let detail = finishes
        .iter()
        .map(|(seat, score)| {
            let tag = if *seat == DEALER_SEAT { "（庄家）" } else { "" };
            let delta = SEAT_ORDER
                .iter()
                .position(|s| s == seat)
                .map(|idx| deltas[idx])
                .unwrap_or(0);
            let beans_text = if delta == 0 { String::new() } else { format!(" 豆{delta:+}") };
            if score.busted {
                format!("{}{} {}点 爆点{beans_text}", seat.short_name(), tag, score.point)
            } else {
                format!("{}{} {}点 {}张{beans_text}", seat.short_name(), tag, score.point, score.card_count)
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
    mut beans: ResMut<SeatBeans>,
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
    // 新对局：豆子重置回初始值（按 R 重开本轮不走这里，豆子跨轮累计）
    beans.reset();
    // 上一局可能停在发牌中途，回到 End，避免吞掉下一次发牌
    deal_state.set_if_different(DealPokerInMatch::End);
    game_state.set_if_different(MatchState::SouthTurn);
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
        **node = POKER_EMPTY_SLOT_TEXT.to_string();
    }
    for (mut node, _slot, _rank) in rank_text_query.iter_mut() {
        **node = BLANK_STRING.to_string();
    }
    // 清空各玩家的总点数
    for (mut node, _player) in player_point_query.iter_mut() {
        **node = BLANK_STRING.to_string();
    }

    game_state.set_if_different(MatchState::SouthTurn);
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
            .init_resource::<DeckCount>()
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
                        Text::new(POKER_EMPTY_SLOT_TEXT),
                        PokerCardTypeSlotWithIndex(index),
                        SinglePokerAreaSlot(owner),
                    ))
                    .id(),
            );
            rank_slots.push(
                world
                    .spawn((
                        Text::new(BLANK_STRING),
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
        app.world().entity(entity).get::<Text>().map(|t| (**t).to_string()).unwrap_or_default()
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
            .spawn((Text::new(BLANK_STRING), PlayerPointShown(MatchState::DealingSouth)))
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
            .spawn((Text::new(BLANK_STRING), PlayerPointShown(MatchState::DealingSouth)))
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

    /// 庄家没有 PlayerFinish 时，不能再无条件判庄家胜。
    /// 闲家若已 10.5 点，应判闲家胜。
    #[test]
    fn missing_dealer_finish_does_not_auto_dealer_win() {
        use crate::rules::MatchWinner;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<MatchState>()
            .init_state::<DealPokerInMatch>()
            .init_resource::<StopOrderCounter>()
            .init_resource::<MatchOutcome>()
            .init_resource::<SeatBeans>()
            .init_resource::<DeckCount>()
            .add_systems(OnEnter(MatchState::Ended), match_ended);

        // 东家 10.5 点已停牌；庄家手上还捏着 7 点没记成绩
        app.world_mut().spawn((
            PlayerFinish {
                seat: MatchState::EastTurn,
                score: SeatScore {
                    point: 10.5,
                    card_count: 2,
                    busted: false,
                    stop_order: 1,
                },
            },
        ));
        app.world_mut().spawn((PokerCard::new(7, PokerSuiteEnum::Spade), PokerCardStatus::OnHand(MatchState::DealingSouth)));

        app.world_mut().resource_mut::<NextState<MatchState>>().set(MatchState::Ended);
        app.update();

        let outcome = app.world().resource::<MatchOutcome>();
        assert_eq!(
            outcome.winner,
            Some(MatchWinner::Seat(MatchState::EastTurn)),
            "闲家 10.5 应胜过未停牌的庄家，不能默认庄家胜"
        );
    }

    /// 一轮结束后豆子按「庄家 vs 每个闲家」逐对结算，跨轮累计，总和守恒。
    #[test]
    fn match_ended_settles_beans_pairwise() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<MatchState>()
            .init_state::<DealPokerInMatch>()
            .init_resource::<StopOrderCounter>()
            .init_resource::<MatchOutcome>()
            .init_resource::<SeatBeans>()
            .init_resource::<DeckCount>()
            .add_systems(OnEnter(MatchState::Ended), match_ended);

        // 南（庄家）9 点已停牌；东 10.5 赢庄家；北 3 点输庄家；西家未参与（空位）
        for (seat, point, order) in [
            (MatchState::DealingSouth, 9.0, 1u64),
            (MatchState::EastTurn, 10.5, 2),
            (MatchState::NorthTurn, 3.0, 3),
        ] {
            app.world_mut().spawn((
                PlayerFinish {
                    seat,
                    score: SeatScore { point, card_count: 2, busted: false, stop_order: order },
                },
            ));
        }
        app.world_mut().spawn(SkipTurn(MatchState::WestTurn));

        app.world_mut().resource_mut::<NextState<MatchState>>().set(MatchState::Ended);
        app.update();

        let beans = *app.world().resource::<SeatBeans>();
        assert_eq!(beans.of(MatchState::DealingSouth), INITIAL_BEANS, "庄家赢北赔东，净 0");
        assert_eq!(beans.of(MatchState::EastTurn), INITIAL_BEANS + ROUND_BET, "赢庄家的东家 +10");
        assert_eq!(beans.of(MatchState::NorthTurn), INITIAL_BEANS - ROUND_BET, "输庄家的北家 -10");
        assert_eq!(beans.beans.iter().sum::<i32>(), INITIAL_BEANS * 4, "豆子总和守恒");

        // 结算文本带上各家的豆子变动
        let text = app.world().resource::<MatchOutcome>().text.clone();
        assert!(text.contains("豆+10"), "结算文本应包含东家的豆子变动：{text}");
        assert!(text.contains("豆-10"), "结算文本应包含北家的豆子变动：{text}");
    }

    /// 按 R 重开本轮不清豆子；从菜单进入新对局才重置回初始值。
    #[test]
    fn restart_keeps_beans_but_new_game_resets_them() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppState>()
            .init_state::<MatchState>()
            .init_state::<DealPokerInMatch>()
            .init_resource::<StopOrderCounter>()
            .init_resource::<MatchOutcome>()
            .init_resource::<SeatBeans>()
            .init_resource::<DeckCount>()
            .insert_resource(MatchPlayerCount::Two)
            .add_systems(OnEnter(MatchState::Ended), match_ended)
            .add_systems(OnEnter(MatchState::Idle), match_cleanup)
            .add_systems(OnEnter(AppState::Game), setup_match_seats);

        // 先记一轮：东 10.5 赢庄家 → 东 +10、南 -10
        app.world_mut().spawn((
            PlayerFinish {
                seat: MatchState::EastTurn,
                score: SeatScore { point: 10.5, card_count: 2, busted: false, stop_order: 1 },
            },
        ));
        app.world_mut().resource_mut::<NextState<MatchState>>().set(MatchState::Ended);
        app.update();
        let after_round = *app.world().resource::<SeatBeans>();
        assert_eq!(after_round.of(MatchState::EastTurn), INITIAL_BEANS + ROUND_BET);

        // 按 R → OnEnter(Idle) → match_cleanup：豆子保持不变
        app.world_mut().resource_mut::<NextState<MatchState>>().set(MatchState::Idle);
        app.update();
        assert_eq!(
            *app.world().resource::<SeatBeans>(),
            after_round,
            "按 R 重开本轮不应清零豆子"
        );

        // 从菜单开新局 → OnEnter(Game) → setup_match_seats：重置回初始值
        app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Game);
        app.update();
        assert_eq!(
            *app.world().resource::<SeatBeans>(),
            SeatBeans::default(),
            "新对局应把豆子重置回初始值"
        );
    }

    /// 牌堆 / 废牌堆文案从 DeckCount / 牌状态同步，不再从 UI 文本反推。
    #[test]
    fn deck_labels_sync_from_card_statuses() {
        let mut app = test_app();
        app.add_systems(Update, update_stage);

        for _ in 0..3 {
            app.world_mut().spawn((PokerCard::new(1, PokerSuiteEnum::Spade), PokerCardStatus::OnTable));
        }
        for _ in 0..2 {
            app.world_mut().spawn((PokerCard::new(2, PokerSuiteEnum::Spade), PokerCardStatus::Used));
        }
        let avail_entity = app.world_mut().spawn((Text::new("stale"), DeckArea::AVAIL)).id();
        let used_entity = app.world_mut().spawn((Text::new("stale"), DeckArea::USED)).id();

        app.update();

        assert_eq!(text_of(&mut app, avail_entity), "牌堆 3");
        assert_eq!(text_of(&mut app, used_entity), "已弃牌 2");
        let deck_count = *app.world().resource::<DeckCount>();
        assert_eq!((deck_count.avail, deck_count.used), (3, 2));
    }
}
