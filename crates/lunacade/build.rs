//! Embeds each cart in `examples` for its example to play, with the files `Cart::from_dir` would
//! read, so an example's binary is that game alone.
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    fn walk(dir: &Path, prefix: &str, files: &mut Vec<(String, PathBuf)>) {
        println!("cargo:rerun-if-changed={}", dir.display());
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            let key = format!("{prefix}{name}");
            if path.is_dir() {
                if !name.starts_with('.') {
                    walk(&path, &format!("{key}/"), files);
                }
            } else if name.ends_with(".mim") || key == "sprites.txt" {
                files.push((key, path));
            }
        }
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    println!("cargo:rerun-if-changed={}", root.display());
    // a copy of the crate without its examples has nothing to embed
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    for dir in entries.map(|entry| entry.unwrap().path()) {
        if !dir.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        walk(&dir, "", &mut files);
        files.sort();
        let mut cart = String::from("lunacade::Cart {\n    files: [\n");
        for (key, path) in files {
            let text = format!("include_str!({:?})", path.display());
            cart += &format!("        ({key:?}.to_owned(), {text}.to_owned()),\n");
        }
        cart += "    ]\n    .into(),\n}\n";
        let name = dir.file_name().unwrap().to_str().unwrap();
        fs::write(out.join(format!("{name}.rs")), cart).unwrap();
    }
}
