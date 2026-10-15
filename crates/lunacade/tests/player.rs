mod runner;

use std::time::Duration;

use lunacade::{FRAME, Mouse, Player};
use runner::machine;

fn buttons() -> Player {
    Player::new(machine(
        "luna::update(|| {
             print((input::held(Button::Up), input::pressed(Button::Up), input::released(Button::Up)));
         });
         luna::draw(|| {});",
    ))
}

#[test]
fn two_keys_hold_one_button() {
    let mut player = buttons();
    assert!(player.key("ArrowUp", true));
    assert!(player.key("KeyW", true));
    assert!(player.key("KeyW", true));
    player.advance(FRAME);
    assert!(player.key("ArrowUp", false));
    player.advance(FRAME);
    assert!(player.key("KeyW", false));
    player.advance(FRAME);
    assert_eq!(
        player.machine.take_output(),
        [
            "[true, true, false]",
            "[true, false, false]",
            "[false, false, true]"
        ]
    );
}

#[test]
fn other_keys_are_ignored() {
    let mut player = buttons();
    assert!(!player.key("KeyQ", true));
    assert!(!player.key("arrowup", true));
    assert_eq!(player.input.held, 0);
}

#[test]
fn taps_and_release() {
    let mut player = buttons();
    player.key("KeyW", true);
    player.key("KeyW", false);
    player.advance(FRAME);
    player.key("KeyW", true);
    player.advance(FRAME);
    player.release();
    player.advance(FRAME);
    player.key("KeyW", false);
    player.advance(FRAME);
    assert_eq!(
        player.machine.take_output(),
        [
            "[false, true, true]",
            "[true, true, false]",
            "[false, false, true]",
            "[false, false, false]"
        ]
    );
}

#[test]
fn mouse_buttons() {
    let mut player = Player::new(machine(
        "luna::update(|| {
             print((input::mouse_held(Mouse::Right), input::mouse_pressed(Mouse::Right)));
         });
         luna::draw(|| {});",
    ));
    player.mouse_button(Mouse::Right, true);
    player.mouse_button(Mouse::Right, false);
    player.advance(FRAME);
    player.mouse_button(Mouse::Right, true);
    player.advance(FRAME);
    player.advance(FRAME);
    assert_eq!(
        player.machine.take_output(),
        ["[false, true]", "[true, true]", "[true, false]"]
    );
}

#[test]
fn frames_keep_pace() {
    let mut player = buttons();
    assert_eq!(player.advance(FRAME / 2), 0);
    assert_eq!(player.advance(FRAME / 2), 1);
    assert_eq!(player.advance(FRAME * 10), 2);
    assert_eq!(player.owed, FRAME);
    assert_eq!(player.advance(Duration::ZERO), 1);
    assert_eq!(player.machine.tick(), 4);
}

#[test]
fn halted_runs_nothing() {
    let mut player = Player::new(machine(
        "luna::update(|| loop {});
         luna::draw(|| {});",
    ));
    assert_eq!(player.advance(FRAME * 2), 1);
    assert!(player.machine.fault().is_some());
    assert_eq!(player.advance(FRAME * 2), 0);
}
