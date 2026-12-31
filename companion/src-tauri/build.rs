//! Puts the `.dhatu` files from `companion/library` into the app, so that it has something to read on the first start.
use std::{env, fs, path::Path};

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../library");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut files: Vec<_> = fs::read_dir(&folder).into_iter().flatten().flatten().map(|file| file.path()).filter(|path| path.extension().is_some_and(|end| end == "dhatu")).collect();
    files.sort();
    let list: String = files.iter().map(|path| format!("({:?}, include_bytes!({:?})),", path.file_name().unwrap_or_default().to_string_lossy(), path.canonicalize().unwrap())).collect();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("starter.rs");
    fs::write(out, format!("const STARTER: &[(&str, &[u8])] = &[{list}];")).unwrap();
    tauri_build::build()
}
