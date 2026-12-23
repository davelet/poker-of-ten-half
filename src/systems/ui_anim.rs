//! 自写 UI 插值动画（P2）：不引入第三方 tween 依赖。
//!
//! 单个 `tick_ui_tweens` 系统推进所有 `UiTween`，覆盖 hover 过渡、行动座位呼吸、
//! 发牌滑入、结算卡弹入、豆子飘字与 Splash 渐隐。

use bevy::{color::{Alpha, Mix}, prelude::*, ui::UiTransform};

use crate::{components::prelude::*, theme::*};

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn tick_ui_tweens(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(
        Entity,
        &mut UiTween,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&mut TextColor>,
        Option<&mut UiTransform>,
        Option<&mut ImageNode>,
    )>,
) {
    let dt = time.delta_secs();
    for (entity, mut tween, background, border, text_color, mut ui_transform, image) in &mut query {
        if tween.duration <= 0.0 {
            continue;
        }
        tween.elapsed += dt;
        let raw = (tween.elapsed / tween.duration).clamp(0.0, 1.0);
        let t = ease_out_cubic(raw);
        let kind = tween.kind;

        match kind {
            TweenKind::BackgroundColor { from, to } => {
                if let Some(mut bg) = background {
                    bg.0 = from.mix(&to, t);
                }
            },
            TweenKind::BorderPulse { base, peak } => {
                // 1s 周期呼吸：alpha 0.6→1，颜色在 base/peak 之间轻微起伏
                let phase = tween.elapsed / tween.duration;
                let wave = 0.5 - 0.5 * (std::f32::consts::TAU * phase).cos();
                let alpha = 0.6 + 0.4 * wave;
                if let Some(mut bc) = border {
                    *bc = BorderColor::all(base.mix(&peak, wave).with_alpha(alpha));
                }
            },
            TweenKind::SlideIn { from } => {
                if let Some(transform) = ui_transform.as_mut() {
                    let remain = 1.0 - t;
                    transform.translation = bevy::ui::Val2::px(from.x * remain, from.y * remain);
                }
            },
            TweenKind::ScaleIn { from, to } => {
                if let Some(transform) = ui_transform.as_mut() {
                    transform.scale = Vec2::splat(from + (to - from) * t);
                }
            },
            TweenKind::FloatUp { from_y, to_y } => {
                if let Some(transform) = ui_transform.as_mut() {
                    transform.translation = bevy::ui::Val2::px(0.0, from_y + (to_y - from_y) * t);
                }
                if let Some(mut color) = text_color {
                    color.0.set_alpha(1.0 - raw);
                }
            },
            TweenKind::FadeOut { from, to } => {
                let alpha = from + (to - from) * t;
                if let Some(mut node) = image {
                    node.color.set_alpha(alpha);
                }
                if let Some(mut color) = text_color {
                    color.0.set_alpha(alpha);
                }
            },
            TweenKind::TextColor { from, to } => {
                if let Some(mut color) = text_color {
                    color.0 = from.mix(&to, t);
                }
            },
        }

        if raw >= 1.0 {
            if tween.looping {
                tween.elapsed %= tween.duration;
            } else if tween.despawn_on_finish {
                commands.entity(entity).despawn();
            } else {
                // 一次性动画完成后移除组件，避免持续占用与重复写回终态
                commands.entity(entity).remove::<UiTween>();
                match kind {
                    TweenKind::SlideIn { .. } => {
                        if let Some(transform) = ui_transform.as_mut() {
                            transform.translation = bevy::ui::Val2::ZERO;
                        }
                    },
                    TweenKind::ScaleIn { to, .. } => {
                        if let Some(transform) = ui_transform.as_mut() {
                            transform.scale = Vec2::splat(to);
                        }
                    },
                    _ => {},
                }
            }
        }
    }
}

/// 把按钮背景色切换成 120ms 插值（F11）
pub fn start_hover_tween(
    commands: &mut Commands,
    entity: Entity,
    from: Color,
    to: Color,
) {
    if from == to {
        commands.entity(entity).remove::<UiTween>();
        return;
    }
    commands.entity(entity).insert(UiTween::once(
        HOVER_TWEEN_DURATION,
        TweenKind::BackgroundColor { from, to },
    ));
}

/// 发牌滑入的起始偏移（从画面中央牌堆方向滑向卡槽，逻辑像素）
pub fn card_slide_from() -> Vec2 {
    Vec2::new(-90.0, 40.0)
}
