//! lunacade, a fantasy console for mimas: its machine, screen and cart format, and the front ends
//! that play a cart in a window ([`play`]) or on a web page (`Console`). A front end gives a
//! [`Player`] the keys, the mouse and the time that has passed, then shows the screen and reads the
//! lines the cart printed.
use std::time::Duration;

mod api {
    pub(crate) mod gfx;
    pub(crate) mod input;
    pub(crate) mod install;
    pub(crate) mod luna;
}
mod cart;
mod check;
mod font;
mod input;
mod machine;
mod player;
mod screen;
mod sheet;
#[cfg(target_family = "wasm")]
mod web;
#[cfg(not(target_family = "wasm"))]
mod window;

pub use api::{
    gfx::Color,
    input::{Button, Mouse},
    install::library,
};
pub use cart::{Cart, CartBuild};
pub use check::{Diagnostic, DiagnosticKind, check, check_with};
pub use host::Library;
pub use input::Input;
pub use machine::Machine;
pub use parse::lex::is_module;
pub use player::Player;
pub use screen::{Clip, PALETTE, Screen};
pub use sheet::{Sheet, read_sheet, write_sheet};
#[cfg(target_family = "wasm")]
pub use web::Console;
#[cfg(not(target_family = "wasm"))]
pub use window::play;

/// The screen's width in pixels.
pub const WIDTH: usize = 256;

/// The screen's height in pixels.
pub const HEIGHT: usize = 144;

/// The width and height of the sprite sheet in pixels.
pub const SHEET_SIZE: usize = 128;

/// The width and height of a sprite in pixels.
pub const SPRITE_SIZE: usize = 8;

/// The most ops a frame, or a cart's top-level code, can run before it faults with "ran out of
/// fuel".
pub const FUEL: u64 = 5_000_000;

/// How long a frame lasts. The console runs 60 of them a second.
pub const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);
