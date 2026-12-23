//! P1/P2 新增的界面组件与动画描述（规则层 `components/game.rs` 保持零改动）。

use bevy::prelude::*;

use crate::MatchState;

/// 座位面板本体：F1/F2/F3 统一刷新描边与底色
#[derive(Component, Debug, Clone, Copy)]
pub struct SeatPanel(pub MatchState);

/// 座位信息行里的状态徽章容器（「行动中」/「爆」/「停」/「庄」）
#[derive(Component, Debug, Clone, Copy)]
pub struct SeatBadgeRow(pub MatchState);

/// 结算后的豆子飘字（+10 / −10），层级高于弹层遮罩
#[derive(Component, Debug, Clone, Copy)]
pub struct FloatingBean(pub MatchState);

/// 一次性弹层根节点（F5 结算 / F8 退出确认）
#[derive(Component, Debug, Clone, Copy)]
pub struct ModalRoot;

/// 弹层内的确认/取消按钮：`true` = 确认，`false` = 取消
#[derive(Component, Debug, Clone, Copy)]
pub struct ConfirmModalButton(pub bool);

/// 音量开关按钮
#[derive(Component, Debug, Clone, Copy)]
pub struct VolumeToggleButton;

/// 顶栏的「庄：X」徽章文本（庄家轮转后由系统刷新）
#[derive(Component, Debug, Clone, Copy)]
pub struct DealerBadgeText;

/// 座位信息行里的「玩家：南（庄）」文本（庄家轮转后由系统刷新）
#[derive(Component, Debug, Clone, Copy)]
pub struct SeatNameText(pub MatchState);

/// 卡槽内的卡牌图片节点（P2 图片牌面 / 卡背）
#[derive(Component, Debug, Clone, Copy)]
pub struct CardSlotImage(pub MatchState, pub u8);

/// 动画类型（自写插值，不引第三方 tween 依赖）
#[derive(Debug, Clone, Copy)]
pub enum TweenKind {
    /// 背景色插值（F11 hover 过渡）
    BackgroundColor { from: Color, to: Color },
    /// 描边色插值 + 呼吸（F1 行动座位）
    BorderPulse { base: Color, peak: Color },
    /// 从牌堆方向滑入卡槽（F10 发牌滑入，逻辑像素偏移）
    SlideIn { from: Vec2 },
    /// 弹层卡片弹入缩放（F5）
    ScaleIn { from: f32, to: f32 },
    /// 上浮渐隐（F6 豆子飘字）
    FloatUp { from_y: f32, to_y: f32 },
    /// 渐隐（F12 Splash logo 淡出）
    FadeOut { from: f32, to: f32 },
    /// 文字颜色插值（F11 按钮文字色过渡）
    TextColor { from: Color, to: Color },
}

/// UI 插值动画组件，由 `systems/ui_anim.rs` 单系统推进
#[derive(Component, Debug, Clone, Copy)]
pub struct UiTween {
    pub elapsed: f32,
    pub duration: f32,
    pub kind: TweenKind,
    /// 结束后是否销毁实体（飘字 / 渐隐后的一次性实体）
    pub despawn_on_finish: bool,
    /// 是否循环（呼吸高亮）
    pub looping: bool,
}

impl UiTween {
    pub fn once(duration: f32, kind: TweenKind) -> Self {
        Self { elapsed: 0.0, duration, kind, despawn_on_finish: false, looping: false }
    }

    pub fn once_despawn(duration: f32, kind: TweenKind) -> Self {
        Self { elapsed: 0.0, duration, kind, despawn_on_finish: true, looping: false }
    }

    pub fn loop_forever(duration: f32, kind: TweenKind) -> Self {
        Self { elapsed: 0.0, duration, kind, despawn_on_finish: false, looping: true }
    }
}
