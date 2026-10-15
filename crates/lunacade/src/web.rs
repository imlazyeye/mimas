//! lunacade on a web page. The page drives a [`Console`] from JavaScript: it loads a cart, passes
//! on the keys and the mouse, calls `advance` with the time that has passed, copies the screen out
//! and reads what the cart printed. Everything that crosses over is a JSON string or a number.
use std::time::Duration;

use wasm_bindgen::prelude::*;

use crate::{Button, Cart, Diagnostic, Machine, Mouse, Player};

/// A cart, running.
#[wasm_bindgen]
pub struct Console {
    player: Player,
}

#[wasm_bindgen]
impl Console {
    /// Loads a cart given as `{files: {path: text}}` and runs its top-level code. `seed` starts
    /// `luna::random`. A cart that doesn't load throws its diagnostics as a JSON array.
    #[wasm_bindgen(constructor)]
    pub fn new(cart_json: &str, seed: f64) -> Result<Console, JsValue> {
        let problems = |list: Vec<Diagnostic>| {
            JsValue::from_str(&serde_json::to_string(&list).unwrap_or_default())
        };
        let cart: Cart = serde_json::from_str(cart_json)
            .map_err(|error| problems(vec![Diagnostic::at("", "", 0..0, error.to_string())]))?;
        let machine = Machine::load(&cart, seed as u64).map_err(problems)?;
        Ok(Console {
            player: Player::new(machine),
        })
    }

    /// Runs the frames that are due after `ms` more milliseconds, and returns how many ran. None
    /// run once the machine has halted.
    pub fn advance(&mut self, ms: f64) -> usize {
        self.player
            .advance(Duration::from_secs_f64(ms.max(0.0) / 1000.0))
    }

    /// Takes a key going down or up, by its `KeyboardEvent.code`, and returns whether it's one of
    /// the console's.
    pub fn key(&mut self, code: &str, down: bool) -> bool {
        self.player.key(code, down)
    }

    /// Presses a button for the next frame without holding it. `button` is its place among
    /// `Button`'s variants (up, down, left, right, A, B, X, Y, Start).
    pub fn press(&mut self, button: usize) {
        if let Some(&button) = Button::ALL.get(button) {
            self.player.press(button);
        }
    }

    /// Moves the mouse, in screen pixels. Anywhere off the screen counts as no mouse.
    pub fn mouse(&mut self, x: i32, y: i32) {
        self.player.mouse(Some((x, y)));
    }

    pub fn mouse_button(&mut self, right: bool, down: bool) {
        let button = if right { Mouse::Right } else { Mouse::Left };
        self.player.mouse_button(button, down);
    }

    /// Lets go of every key and mouse button.
    pub fn release(&mut self) {
        self.player.release();
    }

    /// Writes the screen into `rgba`, which is `WIDTH * HEIGHT * 4` bytes.
    pub fn screen(&self, rgba: &mut [u8]) {
        self.player.machine.screen().write_rgba(rgba);
    }

    /// Takes the lines the cart has printed since the last call.
    pub fn take_output(&mut self) -> Vec<String> {
        self.player.machine.take_output()
    }

    /// The fault that halted the machine as a JSON diagnostic, if one did.
    pub fn fault(&self) -> Option<String> {
        let fault = self.player.machine.fault()?;
        serde_json::to_string(fault).ok()
    }

    /// Replaces the cart's sprite sheet with a `sprites.txt` and returns whether it read without a
    /// problem. Only a console that's given a sheet this way hands its changes back.
    pub fn load_sheet(&mut self, text: &str) -> bool {
        self.player.load_sheet(text)
    }

    /// Takes the sheet as a `sprites.txt` if the cart has changed it since the last load or take.
    pub fn take_sheet(&mut self) -> Option<String> {
        self.player.take_sheet()
    }
}
