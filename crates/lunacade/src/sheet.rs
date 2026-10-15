use crate::{Diagnostic, SHEET_SIZE};

/// The sprite sheet, one palette index per pixel, row by row. Sprite `n` is the 8 by 8 square at
/// `((n % 16) * 8, (n / 16) * 8)`.
pub type Sheet = [u8; SHEET_SIZE * SHEET_SIZE];

/// Reads a `sprites.txt`, which is up to 128 lines of up to 128 hex digits, and the lines it
/// doesn't have are black. Gives every pixel it could read, along with the first problem in the
/// text if there is one.
pub fn read_sheet(text: &str) -> (Sheet, Option<Diagnostic>) {
    let mut sheet = [0; SHEET_SIZE * SHEET_SIZE];
    let mut problem = None;
    let mut offset = 0;
    for (y, chunk) in text.split_inclusive('\n').enumerate() {
        let line = chunk.trim_end_matches(['\r', '\n']);
        for (x, (at, c)) in line.char_indices().enumerate() {
            match c.to_digit(16) {
                Some(color) if x < SHEET_SIZE && y < SHEET_SIZE => {
                    sheet[y * SHEET_SIZE + x] = color as u8;
                }
                _ if problem.is_some() => {}
                _ => {
                    let message = if y >= SHEET_SIZE {
                        format!("a sprite sheet has {SHEET_SIZE} lines at most")
                    } else if x >= SHEET_SIZE {
                        format!("a sprite sheet line has {SHEET_SIZE} digits at most")
                    } else {
                        format!("`{c}` is not a hex digit")
                    };
                    let span = offset + at..offset + at + c.len_utf8();
                    problem = Some(Diagnostic::at("sprites.txt", text, span, message));
                }
            }
        }
        offset += chunk.len();
    }
    (sheet, problem)
}

/// Writes a sheet as a `sprites.txt`, without the black at the end of each line or the black lines
/// at the end, which [`read_sheet`] fills back in.
pub fn write_sheet(sheet: &Sheet) -> String {
    let mut text = String::new();
    let rows: Vec<_> = sheet.chunks(SHEET_SIZE).collect();
    let end = rows.iter().rposition(|row| row.iter().any(|&c| c != 0));
    for row in rows.iter().take(end.map_or(0, |y| y + 1)) {
        let end = row.iter().rposition(|&c| c != 0);
        for &color in row.iter().take(end.map_or(0, |x| x + 1)) {
            text.push(b"0123456789abcdef"[color as usize] as char);
        }
        text.push('\n');
    }
    text
}
