use std::time::Duration;

use crate::{Button, FRAME, Input, Machine, Mouse, Sheet, read_sheet, write_sheet};

/// A [Machine] as a front end plays it, in real time. The front end hands over the keys, the mouse
/// and how much time has passed, and the player runs the frames that are due.
pub struct Player {
    pub machine: Machine,
    /// The controls the next frame gets.
    pub input: Input,
    /// A bit for each of [`KEYS`] that's down.
    pub keys: u32,
    /// Time that has passed without a frame running for it.
    pub owed: Duration,
    /// The sheet as [`Player::load_sheet`] or [`Player::take_sheet`] last saw it, or `None` when
    /// nothing saves the sheet.
    pub saved: Option<Sheet>,
}

/// How many frames run for one call to [`Player::advance`]. Time past that is dropped, so a slow
/// machine slows the game down instead of falling behind for good.
const MAX_FRAMES: usize = 2;

/// Which button each key presses, by the key's code as a browser's `KeyboardEvent.code` names it.
/// winit's `KeyCode` variants have the same names.
const KEYS: [(&str, Button); 17] = [
    ("ArrowUp", Button::Up),
    ("KeyW", Button::Up),
    ("ArrowDown", Button::Down),
    ("KeyS", Button::Down),
    ("ArrowLeft", Button::Left),
    ("KeyA", Button::Left),
    ("ArrowRight", Button::Right),
    ("KeyD", Button::Right),
    ("KeyZ", Button::A),
    ("KeyJ", Button::A),
    ("KeyX", Button::B),
    ("KeyK", Button::B),
    ("KeyC", Button::X),
    ("KeyL", Button::X),
    ("KeyV", Button::Y),
    ("Semicolon", Button::Y),
    ("Enter", Button::Start),
];

impl Player {
    pub fn new(machine: Machine) -> Self {
        Self {
            machine,
            input: Input::default(),
            keys: 0,
            owed: Duration::ZERO,
            saved: None,
        }
    }

    /// Runs the frames that are due after `elapsed` more time, and returns how many ran. None run
    /// once the machine has halted.
    pub fn advance(&mut self, elapsed: Duration) -> usize {
        self.owed += elapsed.min(Duration::from_millis(100));
        let mut ran = 0;
        while ran < MAX_FRAMES && self.owed >= FRAME {
            self.owed -= FRAME;
            let halted = self.machine.frame(&self.input);
            self.input.pressed = 0;
            self.input.released = 0;
            self.input.mouse_pressed = 0;
            if halted {
                break;
            }
            ran += 1;
        }
        self.owed = self.owed.min(FRAME);
        ran
    }

    /// Takes a key going down or up, by its code (see [`KEYS`]), and returns whether it's one of
    /// the console's. Two keys can hold the same button.
    pub fn key(&mut self, code: &str, down: bool) -> bool {
        let Some(index) = KEYS.iter().position(|(key, _)| *key == code) else {
            return false;
        };
        if down {
            self.keys |= 1 << index;
        } else {
            self.keys &= !(1 << index);
        }
        let before = self.input.held;
        let held = KEYS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.keys & 1 << i != 0);
        self.input.held = held.fold(0, |held, (_, (_, button))| held | button.bit());
        self.input.pressed |= self.input.held & !before;
        self.input.released |= before & !self.input.held;
        true
    }

    /// Presses a button for the next frame without holding it, for a shortcut that stands in for
    /// one.
    pub fn press(&mut self, button: Button) {
        self.input.pressed |= button.bit();
    }

    /// Moves the mouse, in screen pixels. A position off the screen is no mouse.
    pub fn mouse(&mut self, at: Option<(i32, i32)>) {
        self.input.mouse = at;
    }

    pub fn mouse_button(&mut self, button: Mouse, down: bool) {
        let bit = button.bit();
        if down {
            self.input.mouse_pressed |= bit & !self.input.mouse_held;
            self.input.mouse_held |= bit;
        } else {
            self.input.mouse_held &= !bit;
        }
    }

    /// Replaces the cart's sprite sheet with a `sprites.txt`, keeping what it can read of a bad
    /// one, and returns whether it read without a problem. From then on [`Player::take_sheet`]
    /// gives back what the cart changes.
    pub fn load_sheet(&mut self, text: &str) -> bool {
        let (sheet, problem) = read_sheet(text);
        self.machine.screen_mut().sheet = sheet;
        self.saved = Some(sheet);
        problem.is_none()
    }

    /// Takes the sheet as a `sprites.txt` if the cart has changed it since the last load or take.
    pub fn take_sheet(&mut self) -> Option<String> {
        let saved = self.saved.as_mut()?;
        let sheet = self.machine.screen().sheet;
        if *saved == sheet {
            return None;
        }
        *saved = sheet;
        Some(write_sheet(saved))
    }

    /// Lets go of every key and mouse button, for when the front end loses focus.
    pub fn release(&mut self) {
        self.keys = 0;
        self.input.released |= self.input.held;
        self.input.held = 0;
        self.input.mouse_held = 0;
    }
}
