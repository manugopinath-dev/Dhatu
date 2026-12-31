//! Makes the key for book updates, and signs the books. Run it only on the computer that keeps the key.
//!
//!     cargo run --release --example publish -- key ~/.dhatu/books.key ../books.pub
//!     cargo run --release --example publish -- sign ~/.dhatu/books.key ../books.pub OUT_FOLDER ../library/*.dhatu
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::SystemTime;

use companion_core::updates::{from_hex, hash_of, to_hex, BookList, Listed};
use companion_core::Library;
use ed25519_dalek::SigningKey;

fn main() -> Result<(), Box<dyn Error>> {
    let given: Vec<String> = std::env::args().skip(1).collect();
    match given.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["key", secret, public] => make_key(secret, public),
        ["sign", secret, public, out, ref books @ ..] if !books.is_empty() => sign(secret, public, Path::new(out), books),
        _ => Err("Use: publish key SECRET PUBLIC, or publish sign SECRET PUBLIC OUT_FOLDER BOOKS...".into()),
    }
}

fn make_key(secret: &str, public: &str) -> Result<(), Box<dyn Error>> {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).map_err(|error| error.to_string())?;
    let mut options = OpenOptions::new();
    // Never writes over a key: the apps that know it could not be updated any more.
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    if let Some(folder) = Path::new(secret).parent() {
        fs::create_dir_all(folder)?;
    }
    options.open(secret)?.write_all(to_hex(&seed).as_bytes())?;
    fs::write(public, to_hex(SigningKey::from_bytes(&seed).verifying_key().as_bytes()) + "\n")?;
    println!("The key is in {secret}. Keep a copy in a safe place, and never share it.");
    Ok(())
}

fn sign(secret: &str, public: &str, out: &Path, books: &[&str]) -> Result<(), Box<dyn Error>> {
    let key = SigningKey::from_bytes(&from_hex(fs::read_to_string(secret)?.trim()).ok_or("This is not a key.")?);
    fs::create_dir_all(out)?;
    let mut list = BookList { made: SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_secs(), books: Vec::new() };
    for path in books.iter().map(Path::new) {
        // The app would refuse a file that this can't open.
        let mut library = Library::default();
        library.add(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let volume = library.volumes().next().ok_or("There is no book.")?;
        let book = Listed { file: volume.file.clone(), title: volume.title()?, size: fs::metadata(path)?.len(), sha256: hash_of(File::open(path)?)? };
        fs::copy(path, out.join(book.asset()))?;
        list.books.push(book);
    }
    let text = list.sign(&key)?;
    BookList::read(&text, &fs::read_to_string(public)?, 0).map_err(|_| "The app has another public key than this one.")?;
    fs::write(out.join("books.txt"), text)?;
    println!("{} books are signed, in {}.", list.books.len(), out.display());
    Ok(())
}
