mod splash_screen;
mod menu;
mod game;
mod command;
mod ui;

pub mod prelude {
    pub use super::{command::*, game::*, menu::*, splash_screen::*, ui::*};
}
