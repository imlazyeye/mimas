use std::{collections::BTreeMap, io, path::Path};

use serde::{Deserialize, Serialize};

use crate::{Diagnostic, Sheet, read_sheet};

/// A cart's files by path.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cart {
    pub files: BTreeMap<String, String>,
}

/// A validated cart with the pieces needed to run it in the machine.
pub struct CartBuild<'a> {
    pub sheet: Sheet,
    pub sources: Vec<(&'a str, &'a str)>,
    pub script: &'a str,
}

impl Cart {
    /// Reads a cart from a folder: its `sprites.txt` and the `.mim` files in it and in its
    /// folders, leaving out everything else. A file's path in the cart is relative to the folder,
    /// with `/` between the parts.
    pub fn from_dir(dir: &Path) -> io::Result<Self> {
        fn walk(dir: &Path, prefix: &str, files: &mut BTreeMap<String, String>) -> io::Result<()> {
            for entry in std::fs::read_dir(dir)? {
                let path = entry?.path();
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                let key = format!("{prefix}{name}");
                if path.is_dir() {
                    if !name.starts_with('.') {
                        walk(&path, &format!("{key}/"), files)?;
                    }
                } else if name.ends_with(".mim") || key == "sprites.txt" {
                    files.insert(key, std::fs::read_to_string(&path)?);
                }
            }
            Ok(())
        }

        let mut files = BTreeMap::new();
        walk(dir, "", &mut files)?;
        Ok(Self { files })
    }

    /// The `.mim` files that open with `module`, in path order.
    pub fn modules(&self) -> impl Iterator<Item = (&str, &str)> {
        self.mim_files(true)
    }

    /// The `.mim` files that aren't modules, in path order.
    pub fn scripts(&self) -> impl Iterator<Item = (&str, &str)> {
        self.mim_files(false)
    }

    /// The cart's script as its path and text, unless it has none or several.
    pub fn script(&self) -> Option<(&str, &str)> {
        let mut scripts = self.scripts();
        scripts.next().filter(|_| scripts.next().is_none())
    }

    fn mim_files(&self, modules: bool) -> impl Iterator<Item = (&str, &str)> {
        let files = self.files.iter().filter(move |(path, text)| {
            path.ends_with(".mim") && parse::lex::is_module(text) == modules
        });
        files.map(|(path, text)| (path.as_str(), text.as_str()))
    }

    /// Checks everything about the cart that doesn't need the compiler, and gives every problem
    /// it finds. A cart has one script among its `.mim` files, at its top rather than in a folder,
    /// and its `sprites.txt` has to read without a problem (see [`read_sheet`]).
    pub fn validate(&self) -> Result<CartBuild<'_>, Vec<Diagnostic>> {
        let mut problems = Vec::new();
        let scripts: Vec<_> = self.scripts().collect();
        match scripts[..] {
            [(path, text)] if path.contains('/') => {
                let message = "a cart's script sits at its top, not in a folder";
                problems.push(Diagnostic::at(path, text, 0..0, message));
            }
            [_] => {}
            [] => problems.push(Diagnostic::at("", "", 0..0, "a cart has no script to run")),
            _ => {
                let names: Vec<_> = scripts.iter().map(|(path, _)| *path).collect();
                let message = format!("a cart has several scripts: {}", names.join(", "));
                for (path, text) in &scripts {
                    problems.push(Diagnostic::at(path, text, 0..0, &message));
                }
            }
        }
        let sprites = self.files.get("sprites.txt").map_or("", String::as_str);
        let (sheet, problem) = read_sheet(sprites);
        problems.extend(problem);
        match scripts[..] {
            [(script, _)] if problems.is_empty() => Ok(CartBuild {
                sheet,
                sources: self.sources(),
                script,
            }),
            _ => Err(problems),
        }
    }

    /// The `.mim` files as the paths and texts `Vm::compile_files` takes.
    pub fn sources(&self) -> Vec<(&str, &str)> {
        self.modules().chain(self.script()).collect()
    }
}
