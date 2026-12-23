use bevy::prelude::Component;

#[derive(Component)]
pub struct OnMenuScreen;

/// 菜单里对手数量 stepper 的中间数值文本
#[derive(Component, Debug)]
pub struct OpponentCountLabel;

#[derive(Component, Debug)]
pub enum ButtonOnMenuPage {
    StartGameButton,
    ExitGameButton,
    PrevOpponentCountButton,
    NextOpponentCountButton,
}
