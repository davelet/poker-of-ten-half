use std::{collections::HashMap, sync::OnceLock};

use bevy::{asset::Handle, audio::AudioSource, prelude::*, text::Font};

use crate::components::prelude::{PokerCard, PokerSuiteEnum};

pub const MENU_TITLE: &str = "推十点半";
pub const APP_FONT: &str = "Alibaba-PuHuiTi-Regular.otf";
pub const APP_ICON: &str = "poker-title.png";
pub const CARD_BACK_IMAGE: &str = "cards/card_back.png";
pub const FELT_PATTERN_IMAGE: &str = "felt_pattern.png";
pub const SOUND_DEAL: &str = "audio/deal.wav";
pub const SOUND_CLICK: &str = "audio/click.wav";
pub const SOUND_RESULT: &str = "audio/result.wav";

// Replace unsafe global variables with resources
#[derive(Resource, Default)]
pub struct FontAssets {
    pub han_font: Option<Handle<Font>>,
}

#[derive(Resource, Default)]
pub struct ImageAssets {
    pub app_icon: Option<Handle<Image>>,
}

/// 54 张牌面 + 卡背 + 毡面暗纹的预加载句柄（Splash 阶段一次加载，避免发牌时才加载闪烁）
#[derive(Resource, Default)]
pub struct CardImageAssets {
    pub faces: HashMap<(u8, i8), Handle<Image>>,
    pub back: Option<Handle<Image>>,
    pub felt: Option<Handle<Image>>,
}

impl CardImageAssets {
    /// 花色索引：0 黑桃 / 1 红桃 / 2 方片 / 3 梅花 / 4 Joker
    pub fn suite_index(suite: PokerSuiteEnum) -> u8 {
        match suite {
            PokerSuiteEnum::Spade => 0,
            PokerSuiteEnum::Heart => 1,
            PokerSuiteEnum::Diamond => 2,
            PokerSuiteEnum::Club => 3,
            PokerSuiteEnum::Joker => 4,
        }
    }

    pub fn face(&self, card: &PokerCard) -> Option<&Handle<Image>> {
        self.faces.get(&(Self::suite_index(card.suite.suite), card.rank.rank))
    }

    pub fn path_of(suite: PokerSuiteEnum, rank: i8) -> String {
        match suite {
            PokerSuiteEnum::Spade => format!("cards/spade_{rank}.png"),
            PokerSuiteEnum::Heart => format!("cards/heart_{rank}.png"),
            PokerSuiteEnum::Diamond => format!("cards/diamond_{rank}.png"),
            PokerSuiteEnum::Club => format!("cards/club_{rank}.png"),
            PokerSuiteEnum::Joker => {
                if rank == -1 { "cards/joker_big.png".to_string() } else { "cards/joker_small.png".to_string() }
            },
        }
    }
}

/// 三件音效（发牌 / 按钮 / 结算）的预加载句柄
#[derive(Resource, Default)]
pub struct SoundAssets {
    pub deal: Option<Handle<AudioSource>>,
    pub click: Option<Handle<AudioSource>>,
    pub result: Option<Handle<AudioSource>>,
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

pub const PLAYER_PLOT_TEXT: &str = "玩家：";
pub const BLANK_STRING: &str = "";
// 按钮文案 = 动作 + 单字母快捷键（不回显功能键；回车作为各界面主操作的加速键写在提示行）
pub const START_BUTTON_TEXT: &str = "来一局 C";
pub const EXIT_BUTTON_TEXT: &str = "退出 Q";
pub const RETURN_TO_MENU_BUTTON_TEXT: &str = "返回菜单 B";
pub const RENEW_GAME_BUTTON_TEXT: &str = "重新开始 R";
pub const DEAL_POKER_BUTTON_TEXT: &str = "要一张牌 N";
pub const STOP_DEALING_BUTTON_TEXT: &str = "我牌够了 J";
pub const POKER_EMPTY_SLOT_TEXT: &str = "空位";
pub const TOTAL_POINT_TEXT: &str = "总点数：";
pub const PLAYER_BEANS_TEXT: &str = "豆子";
pub const POKER_DECK_AVAILABLE_TEXT: &str = "牌堆";
pub const POKER_USED_TEXT: &str = "已弃牌";
pub const VOLUME_ON_TEXT: &str = "音效：开 S";
pub const VOLUME_OFF_TEXT: &str = "音效：关 S";
pub const MENU_SHORTCUTS_TEXT: &str = "C/回车 开局 · P 加对手 · M 减对手 · Q 退出";
pub const GAME_SHORTCUTS_TEXT: &str = "N/回车 要牌 · J 停牌 · R 重开 · B 返回菜单 · Q 退出 · S 音效";
