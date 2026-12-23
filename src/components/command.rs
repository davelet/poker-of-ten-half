use bevy::prelude::*;

/// 玩家在一屏内能表达的意图。
///
/// 键盘按键与鼠标点击都只负责产出这条消息，真正的规则推进集中在
/// `handle_game_command` 一处——不再像 0.14 那样伪造 `KeyboardInput` 事件
/// 去骗过按键系统。
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameCommand {
    /// 从菜单开局
    StartGame,
    /// 要一张牌（N）
    DrawCard,
    /// 我牌够了（J）
    StopDealing,
    /// 重开一局（R）
    Restart,
    /// 返回菜单（B）
    BackToMenu,
    /// 退出程序（Q）
    ExitApp,
    /// 切换对手数量（菜单里的 P，循环 1→2→3→1）
    NextOpponentCount,
    /// stepper 按步长调整对手数量（-1 / +1，边界内生效）
    StepOpponentCount(i8),
}

/// 按钮三种状态的配色，交给统一的 `update_button_colors` 渲染。
#[derive(Component, Debug, Clone, Copy)]
pub struct ButtonColors {
    pub normal: Color,
    pub hovered: Color,
    pub pressed: Color,
}

impl ButtonColors {
    pub const fn new(normal: Color, hovered: Color, pressed: Color) -> Self {
        Self { normal, hovered, pressed }
    }
}
