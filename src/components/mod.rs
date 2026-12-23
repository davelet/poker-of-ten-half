mod splash_screen;
mod menu;
mod game;
mod command;

pub mod prelude {
    pub use super::{command::*, game::*, menu::*, splash_screen::*};
}
