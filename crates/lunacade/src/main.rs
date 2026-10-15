//! Plays a cart folder in a window, or writes out what the web player and an editor need.
//!
//! ```text
//! lunacade <cart dir>         plays the cart
//! lunacade api <out>          writes the cart API as a manifest
//! lunacade pack <cart dir>    prints the cart as the JSON the web player loads
//! ```
use std::{path::Path, process::ExitCode};

use lunacade::{Cart, library, play};

fn main() -> ExitCode {
    fn cart(dir: &str) -> Option<Cart> {
        let cart = Cart::from_dir(Path::new(dir));
        cart.map_err(|error| eprintln!("{dir}: {error}")).ok()
    }

    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["api", out] => {
            let out = Path::new(out);
            let written = match out.parent() {
                Some(dir) => std::fs::create_dir_all(dir),
                None => Ok(()),
            }
            .and_then(|()| mimas::write_api(&library(), out));
            match written {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{}: {error}", out.display());
                    ExitCode::FAILURE
                }
            }
        }
        ["pack", dir] => match cart(dir) {
            Some(cart) => {
                println!("{}", serde_json::to_string(&cart).unwrap());
                ExitCode::SUCCESS
            }
            None => ExitCode::FAILURE,
        },
        [dir] => match cart(dir) {
            Some(cart) => {
                let name = Path::new(dir).file_name().and_then(|name| name.to_str());
                play(name.unwrap_or("lunacade"), &cart)
            }
            None => ExitCode::FAILURE,
        },
        _ => {
            eprintln!("usage: lunacade <cart dir> | lunacade api <out> | lunacade pack <cart dir>");
            ExitCode::FAILURE
        }
    }
}
