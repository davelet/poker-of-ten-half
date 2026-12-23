//! 界面主题：色板、字阶、按钮规格与卡尺寸常量（P0）。
//!
//! 所有颜色以 WCAG 对比度复算：深底（felt/panel）用 `text_on_dark` / `text_muted` / `accent`，
//! 亮底（card_face / 金底按钮）用 `text_on_light` / `*_on_light`；金色禁止放在米白卡面上。
//! 对应设计文档：`界面与体验优化方案.md` 3.1 / 3.2 / 3.6。

use bevy::prelude::*;

use crate::components::prelude::ButtonColors;

// ---------------------------------------------------------------------------
// 色板（深底 / 亮底双塔）
// ---------------------------------------------------------------------------

pub const FELT: Color = Color::srgb_u8(14, 75, 51);
pub const PANEL: Color = Color::srgb_u8(21, 34, 27);
/// 座位面板：半透明 `panel` 叠加在 `felt` 上
pub const PANEL_SEAT: Color = Color::srgba(21.0 / 255.0, 34.0 / 255.0, 27.0 / 255.0, 0.72);
pub const CARD_FACE: Color = Color::srgb_u8(247, 244, 236);

pub const TEXT_ON_DARK: Color = Color::srgb_u8(242, 239, 230);
pub const TEXT_ON_LIGHT: Color = Color::srgb_u8(34, 39, 31);
pub const TEXT_MUTED: Color = Color::srgb_u8(166, 188, 173);

pub const ACCENT: Color = Color::srgb_u8(232, 180, 74);
/// hover 提亮 10%
pub const ACCENT_HOVER: Color = Color::srgb_u8(255, 198, 81);
/// pressed 加深 15%
pub const ACCENT_PRESSED: Color = Color::srgb_u8(197, 153, 63);
/// 次按钮 hover 淡金底
pub const GOLD_HOVER: Color = Color::srgb_u8(243, 217, 160);
pub const GOLD_PRESSED: Color = Color::srgb_u8(229, 197, 133);

pub const SUIT_RED: Color = Color::srgb_u8(192, 57, 43);
pub const SUIT_BLACK: Color = Color::srgb_u8(34, 39, 31);
pub const DANGER: Color = Color::srgb_u8(242, 112, 95);
pub const DANGER_ON_LIGHT: Color = Color::srgb_u8(176, 58, 46);
pub const SUCCESS: Color = Color::srgb_u8(87, 181, 132);
pub const SUCCESS_ON_LIGHT: Color = Color::srgb_u8(46, 125, 91);

pub const BORDER_ON_CARD: Color = Color::srgb_u8(216, 210, 196);
pub const BORDER_ON_DARK: Color = Color::srgb_u8(90, 110, 98);
/// 结算弹层遮罩
pub const SCRIM: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
/// 对手卡背（F13：不显示花色/rank，只显示卡背色块）
pub const CARD_BACK: Color = Color::srgb_u8(35, 78, 62);
/// 停牌座位底色（alpha 0.35，逐节点设 alpha，Bevy 0.20 无透明度继承）
pub const PANEL_SEAT_STOPPED: Color = Color::srgba(21.0 / 255.0, 34.0 / 255.0, 27.0 / 255.0, 0.35);
/// 徽章底色：爆点用 danger 底 + 深字（成对校验 ≥ 4.5:1）
pub const BADGE_DANGER_BG: Color = DANGER;
pub const BADGE_MUTED_BG: Color = Color::srgb_u8(60, 76, 67);
pub const BADGE_ACTIVE_BG: Color = ACCENT;
/// 结算弹层卡片宽度
pub const RESULT_MODAL_WIDTH: f32 = 640.0;

// ---------------------------------------------------------------------------
// 字阶（4 档）
// ---------------------------------------------------------------------------

pub const FONT_DISPLAY: f32 = 40.0;
pub const FONT_H1: f32 = 28.0;
pub const FONT_BODY: f32 = 20.0;
pub const FONT_SUB: f32 = 16.0;

// ---------------------------------------------------------------------------
// 尺寸规格（1280×720 设计稿）
// ---------------------------------------------------------------------------

// 仅桌面端用于窗口最小尺寸约束；Web 端由 index.html 按同一设计尺寸等比缩放
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub const WINDOW_MIN_WIDTH: f32 = 1280.0;
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub const WINDOW_MIN_HEIGHT: f32 = 720.0;

pub const HEADER_HEIGHT: f32 = 64.0;
pub const BOTTOM_BAR_HEIGHT: f32 = 84.0;
pub const BUTTON_HEIGHT: f32 = 40.0;
pub const BUTTON_WIDTH: f32 = 220.0;

/// 座位内三行紧排：信息行 28 / 卡区 flex_grow / 点数行 30，行间无 gap、卡区无 padding
pub const SEAT_INFO_ROW_HEIGHT: f32 = 28.0;
pub const SEAT_POINT_ROW_HEIGHT: f32 = 30.0;
pub const SEAT_PADDING: f32 = 8.0;

pub const CARD_W_NS: f32 = 89.0;
pub const CARD_H_NS: f32 = 125.0;
pub const CARD_W_EW: f32 = 67.0;
pub const CARD_H_EW: f32 = 94.0;
pub const CARD_GAP: f32 = 8.0;
pub const CARD_RADIUS: f32 = 8.0;
pub const SEAT_RADIUS: f32 = 10.0;
pub const BUTTON_RADIUS: f32 = 8.0;

// ---------------------------------------------------------------------------
// 按钮三态
// ---------------------------------------------------------------------------

/// 按钮风格标记：挂载在按钮实体上，供 `update_button_colors` 同步文字颜色
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeButtonKind {
    Primary,
    Secondary,
}

pub fn button_colors(kind: ThemeButtonKind) -> ButtonColors {
    match kind {
        ThemeButtonKind::Primary => {
            ButtonColors::new(ACCENT, ACCENT_HOVER, ACCENT_PRESSED)
        },
        ThemeButtonKind::Secondary => {
            ButtonColors::new(Color::NONE, GOLD_HOVER, GOLD_PRESSED)
        },
    }
}

/// 按钮文字颜色：主按钮恒用深字；次按钮常态米白字、hover/pressed 淡金底上换深字
pub fn button_text_color(kind: ThemeButtonKind, active: bool) -> Color {
    match kind {
        ThemeButtonKind::Primary => TEXT_ON_LIGHT,
        ThemeButtonKind::Secondary => {
            if active { TEXT_ON_LIGHT } else { TEXT_ON_DARK }
        },
    }
}

// ---------------------------------------------------------------------------
// 动效时长（秒，P2）
// ---------------------------------------------------------------------------

pub const HOVER_TWEEN_DURATION: f32 = 0.12;
pub const CARD_SLIDE_DURATION: f32 = 0.25;
pub const BREATH_DURATION: f32 = 1.0;
pub const SPLASH_FADE_DURATION: f32 = 0.30;
pub const MODAL_POP_DURATION: f32 = 0.22;
pub const FLOAT_BEAN_DURATION: f32 = 0.80;
