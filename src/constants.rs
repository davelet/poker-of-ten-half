use std::sync::OnceLock;

use bevy::{
    asset::Handle,
    color::{palettes::css::*, Color},
    prelude::*,
    text::Font,
    ui::BackgroundColor,
};

pub const MENU_TITLE: &str = "推十点半";
pub const APP_FONT: &str = "Alibaba-PuHuiTi-Regular.otf";
pub const APP_ICON: &str = "poker-title.png";

// Replace unsafe global variables with resources
#[derive(Resource, Default)]
pub struct FontAssets {
    pub han_font: Option<Handle<Font>>,
}

#[derive(Resource, Default)]
pub struct ImageAssets {
    pub app_icon: Option<Handle<Image>>,
}

#[derive(Resource, Default)]
pub struct PanicState {
    pub flag: bool,
}

// 启动时（Splash）一次性写入的全局句柄。
//
// 用 `OnceLock` 而不是 `static mut`：写入只发生一次、读取无数据竞争，
// 既去掉了 unsafe 和 static_mut_refs 警告，语义也和「启动资源」一致。
/// 界面统一的中文字体（Splash 阶段加载）
pub static HAN_FONT: OnceLock<Handle<Font>> = OnceLock::new();
/// 标题/Logo 图片（Splash 阶段加载）
pub static ICON_IMAGE: OnceLock<Handle<Image>> = OnceLock::new();
/// 是否发生过 panic（panic hook 里置位）
pub static PANIC_FLAG: OnceLock<bool> = OnceLock::new();

pub const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);
pub const PLAYER_PLOT_TEXT: &str = "玩家：";
pub const BLANK_STRING: &str = "";
pub const START_BUTTON_TEXT: &str = "来一局(C)";
pub const EXIT_BUTTON_TEXT: &str = "退出程序(Q)";
pub const RETURN_TO_MENU_BUTTON_TEXT: &str = "返回前页(B)";
pub const RENEW_GAME_BUTTON_TEXT: &str = "重新开始(R)";
pub const DEAL_POKER_BUTTON_TEXT: &str = "发一张牌(N)";
pub const STOP_DEALING_BUTTON_TEXT: &str = "我牌够了(J)";
pub const POKER_EMPTY_SLOT_TEXT: &str = "空位";
pub const TOTAL_POINT_TEXT: &str = "总点数：";
pub const PLAYER_BEANS_TEXT: &str = "豆子";
pub const POKER_DECK_AVAILABLE_TEXT: &str = "牌堆";
pub const POKER_USED_TEXT: &str = "已弃牌";
pub const START_BUTTON_NORMAL_COLOR: BackgroundColor = BackgroundColor(Color::Srgba(CRIMSON));
pub const START_BUTTON_HOVER_COLOR: BackgroundColor = BackgroundColor(Color::Srgba(GREEN));
// pub const START_BUTTON_CLICK_COLOR: BackgroundColor = BackgroundColor(Color::Srgba(CRIMSON));
