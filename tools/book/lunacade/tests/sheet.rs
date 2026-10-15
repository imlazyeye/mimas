use std::path::Path;

use lunacade::{Button, Cart, Color, FRAME, Machine, Mouse, Player};

fn open(text: &str) -> (Player, bool) {
    let dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/pixels"));
    let machine = Machine::load(&Cart::from_dir(dir).unwrap(), 0).unwrap();
    let mut editor = Player::new(machine);
    let clean = editor.load_sheet(text);
    (editor, clean)
}

fn draw(editor: &mut Player, x: i32, y: i32, right: bool) {
    let button = if right { Mouse::Right } else { Mouse::Left };
    editor.mouse(Some((x, y)));
    editor.mouse_button(button, true);
    editor.mouse_button(button, false);
    step(editor);
    assert_eq!(editor.machine.fault(), None);
}

fn undo(editor: &mut Player) {
    editor.mouse(None);
    editor.press(Button::A);
    step(editor);
}

fn step(player: &mut Player) {
    assert_eq!(player.advance(FRAME), 1);
}

fn file(text: &str) -> Cart {
    Cart {
        files: [
            ("main.mim".to_owned(), "luna::draw(|| {});".to_owned()),
            ("sprites.txt".to_owned(), text.to_owned()),
        ]
        .into(),
    }
}

#[test]
fn opening_and_selecting_never_rewrites_the_file() {
    for text in [
        "",
        "C0\r\n\n",
        "not hex!",
        &"f".repeat(129),
        &"\n".repeat(130),
    ] {
        let (mut editor, clean) = open(text);
        assert_eq!(editor.take_sheet(), None);
        draw(&mut editor, 20, 20, false); // select a sprite
        draw(&mut editor, 173, 110, false); // select a color
        assert_eq!(editor.take_sheet(), None);
        assert_eq!(clean, file(text).validate().is_ok());
    }
}

#[test]
fn changed_sheet_round_trips_and_only_exports_once() {
    let (mut editor, _) = open("A\r\n");
    draw(&mut editor, 161, 9, false); // draw white at (1,0)
    assert_eq!(editor.take_sheet().as_deref(), Some("ac\n"));
    assert_eq!(editor.take_sheet(), None);
    undo(&mut editor);
    assert_eq!(editor.take_sheet().as_deref(), Some("a\n"));
    draw(&mut editor, 149, 9, true);
    assert_eq!(editor.take_sheet().as_deref(), Some(""));
    draw(&mut editor, 130, 134, false); // last sprite
    draw(&mut editor, 233, 93, false); // last pixel in the sheet
    let text = editor.take_sheet().unwrap();
    let cart = file(&text);
    let sheet = cart.validate().unwrap().sheet;
    assert_eq!(sheet[128 * 128 - 1], Color::White as u8);
    assert_eq!(sheet.iter().filter(|&&c| c != 0).count(), 1);
    let (mut reloaded, clean) = open(&text);
    assert!(clean);
    assert_eq!(reloaded.take_sheet(), None);
    // A new file starts a new history.
    undo(&mut reloaded);
    assert_eq!(reloaded.take_sheet(), None);
}

#[test]
fn malformed_text_is_normalized_only_after_a_real_edit() {
    let (mut editor, clean) = open("F!2\n");
    assert!(!clean);
    draw(&mut editor, 161, 9, true); // erasing an already-black invalid cell is not an edit
    assert_eq!(editor.take_sheet(), None);
    draw(&mut editor, 161, 9, false);
    let text = editor.take_sheet().unwrap();
    assert_eq!(text, "fc2\n");
    assert!(file(&text).validate().is_ok());
}

#[test]
fn game_sheet_mutations_never_export_an_editor_document() {
    let source = "luna::draw(|| gfx::set_sheet_pixel(std::math::ivec2(0, 0), Color::Red));";
    let cart = Cart {
        files: [("game.mim".to_owned(), source.to_owned())].into(),
    };
    let mut game = Player::new(Machine::load(&cart, 0).unwrap());
    step(&mut game);
    assert_eq!(game.machine.fault(), None);
    assert_eq!(game.take_sheet(), None);
}
