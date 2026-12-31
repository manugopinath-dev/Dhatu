//! Connects the screens to `companion-core`. Everything runs on the phone, and the app has no use for a network.
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use companion_core::{Companion, Library, LibraryError, Reply};
use serde::Serialize;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Manager, State};

include!(concat!(env!("OUT_DIR"), "/starter.rs"));

struct Talk(Mutex<Companion>);
impl Talk {
    fn lock(&self) -> MutexGuard<'_, Companion> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }
}

#[derive(Serialize)]
struct Book {
    file: String,
    title: String,
    verses: i64,
}
#[derive(Serialize)]
struct Shelf {
    books: Vec<Book>,
    credits: Vec<(String, String)>,
}

type Answer<T> = Result<T, String>;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn folder(app: &AppHandle) -> Answer<PathBuf> {
    let folder = app.path().app_data_dir().map_err(text)?.join("library");
    fs::create_dir_all(&folder).map_err(text)?;
    Ok(folder)
}

/// The name of a file comes from outside, so it can't be a path to another place.
fn is_name(name: &str) -> bool {
    name.strip_suffix(".dhatu").is_some_and(|stem| !stem.is_empty() && stem.len() < 100 && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

fn shelf_of(library: &Library) -> Result<Shelf, LibraryError> {
    let mut shelf = Shelf { books: Vec::new(), credits: Vec::new() };
    for volume in library.volumes() {
        shelf.books.push(Book { file: volume.file.clone(), title: volume.title()?, verses: volume.size()? });
        for credit in volume.credits()? {
            if !shelf.credits.contains(&credit) {
                shelf.credits.push(credit);
            }
        }
    }
    Ok(shelf)
}

#[tauri::command(async)]
fn shelf(talk: State<Talk>) -> Answer<Shelf> {
    shelf_of(&talk.lock().library).map_err(text)
}

#[tauri::command(async)]
fn say(talk: State<Talk>, text: String) -> Answer<Reply> {
    talk.lock().say(&text).map_err(|error| error.to_string())
}

/// Takes the next piece of a file.
#[tauri::command(async)]
fn add_piece(app: AppHandle, request: Request) -> Answer<()> {
    let InvokeBody::Raw(bytes) = request.body() else { return Err("The book did not arrive as a file.".into()) };
    let at: u64 = request.headers().get("at").and_then(|at| at.to_str().ok()?.parse().ok()).ok_or("A piece of the book came without its place.")?;
    let mut file = OpenOptions::new().create(true).write(true).truncate(at == 0).open(folder(&app)?.join("new.part")).map_err(text)?;
    file.seek(SeekFrom::Start(at)).and_then(|_| file.write_all(bytes)).map_err(text)
}

/// Checks the new file before it takes the place of an old one.
#[tauri::command(async)]
fn finish_book(app: AppHandle, talk: State<Talk>, name: String, size: u64) -> Answer<Shelf> {
    let part = folder(&app)?.join("new.part");
    let checked = match fs::metadata(&part) {
        _ if !is_name(&name) => Err("A book is a file that ends in .dhatu.".into()),
        Ok(file) if file.len() == size => Library::default().add(&part).map_err(text),
        _ => Err("The book did not arrive in one piece. Please try again.".into()),
    };
    if let Err(problem) = checked {
        let _ = fs::remove_file(&part);
        return Err(problem);
    }
    let mut companion = talk.lock();
    let path = folder(&app)?.join(&name);
    // Windows can't replace a file that is open.
    companion.library.remove(&name);
    let moved = fs::rename(&part, &path).map_err(text);
    companion.library.add(&path).map_err(text)?;
    moved.and_then(|()| shelf_of(&companion.library).map_err(text))
}

#[tauri::command(async)]
fn remove_book(app: AppHandle, talk: State<Talk>, name: String) -> Answer<Shelf> {
    if !is_name(&name) {
        return Err("There is no such book.".into());
    }
    let mut companion = talk.lock();
    companion.library.remove(&name);
    fs::remove_file(folder(&app)?.join(&name)).map_err(text)?;
    shelf_of(&companion.library).map_err(text)
}

/// Opens every book on the phone. One damaged file doesn't keep the others away.
fn open_all(app: &AppHandle) -> Answer<Library> {
    let folder = folder(app)?;
    // Only once, so that a book that someone removed stays away.
    let mark = folder.join(".started");
    if !mark.exists() {
        for (name, bytes) in STARTER {
            fs::write(folder.join(name), bytes).map_err(text)?;
        }
        fs::write(mark, "").map_err(text)?;
    }
    let mut library = Library::default();
    for file in fs::read_dir(folder).map_err(text)?.flatten() {
        if is_name(&file.file_name().to_string_lossy()) {
            if let Err(problem) = library.add(&file.path()) {
                eprintln!("{}: {problem}", file.path().display());
            }
        }
    }
    Ok(library)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let skill = dhatu::unpack_skill(include_str!("../../../examples/devices.skill.txt").trim_end())?;
            app.manage(Talk(Mutex::new(Companion::new(open_all(app.handle())?, Some(skill)))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![shelf, say, add_piece, finish_book, remove_book])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}

#[cfg(test)]
mod tests {
    use super::is_name;

    #[test]
    fn names_stay_in_the_library() {
        assert!(is_name("mahabharata-01.dhatu"));
        for name in ["../a.dhatu", "a/b.dhatu", ".dhatu", "a.sqlite", "a.dhatu/..", "a\\b.dhatu"] {
            assert!(!is_name(name), "{name}");
        }
    }
}
