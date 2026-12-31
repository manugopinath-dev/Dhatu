//! Connects the screens to `companion-core`. Everything runs on the phone, and the app has no use for a network.
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use companion_core::{Companion, Date, Library, LibraryError, Parts, Reply, Towns, CREDIT};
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

/// The answer, and what the conversation is about now.
#[derive(Serialize)]
struct Said {
    reply: Reply,
    subject: Option<String>,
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
    shelf.credits.push(("towns".into(), CREDIT.into()));
    Ok(shelf)
}

/// The towns of a state to choose from.
#[tauri::command(async)]
fn towns(talk: State<Talk>, state: String) -> Towns {
    talk.lock().towns(&state)
}

#[tauri::command(async)]
fn shelf(talk: State<Talk>) -> Answer<Shelf> {
    shelf_of(&talk.lock().library).map_err(text)
}

#[tauri::command(async)]
fn say(talk: State<Talk>, text: String, today: String) -> Answer<Said> {
    let mut companion = talk.lock();
    companion.today = Date::read(&today);
    let reply = companion.say(&text).map_err(|error| error.to_string())?;
    Ok(Said { reply, subject: companion.subject().map(String::from) })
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

/// Puts the books that came with the app into the library, and again when an update of the app has another version of them.
/// A book that someone removed stays away.
fn put_starter(folder: &Path, starter: &[(&str, &[u8])]) -> std::io::Result<()> {
    let mark = folder.join(".started");
    let before = fs::read_to_string(&mark).unwrap_or_default();
    let mut now = String::new();
    for (name, bytes) in starter {
        let mut hash = DefaultHasher::new();
        bytes.hash(&mut hash);
        let line = format!("{name} {:x}", hash.finish());
        let is_known = before.lines().any(|old| old.split(' ').next() == Some(*name));
        let path = folder.join(name);
        if !before.lines().any(|old| old == line) && (!is_known || path.exists()) {
            fs::write(&path, bytes)?;
        }
        now += &line;
        now.push('\n');
    }
    if now != before { fs::write(mark, now) } else { Ok(()) }
}

/// Opens every book on the phone. One damaged file doesn't keep the others away.
fn open_all(app: &AppHandle) -> Answer<Library> {
    let folder = folder(app)?;
    put_starter(&folder, STARTER).map_err(text)?;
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
            app.manage(Talk(Mutex::new(Companion::new(open_all(app.handle())?, Some(Parts::starter())))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![shelf, say, towns, add_piece, finish_book, remove_book])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}

#[cfg(test)]
mod tests {
    use super::{is_name, put_starter};
    use std::fs;

    #[test]
    fn names_stay_in_the_library() {
        assert!(is_name("mahabharata-01.dhatu"));
        for name in ["../a.dhatu", "a/b.dhatu", ".dhatu", "a.sqlite", "a.dhatu/..", "a\\b.dhatu"] {
            assert!(!is_name(name), "{name}");
        }
    }

    #[test]
    fn an_update_brings_new_books_and_keeps_removed_ones_away() {
        let folder = std::env::temp_dir().join(format!("companion-starter-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let read = |name: &str| fs::read(folder.join(name)).ok();
        // The first version left an empty mark.
        fs::write(folder.join(".started"), "").unwrap();
        fs::write(folder.join("a.dhatu"), "old").unwrap();
        put_starter(&folder, &[("a.dhatu", b"1"), ("b.dhatu", b"1")]).unwrap();
        assert_eq!((read("a.dhatu"), read("b.dhatu")), (Some(b"1".to_vec()), Some(b"1".to_vec())));
        // The same app again leaves a file alone that someone replaced.
        fs::remove_file(folder.join("b.dhatu")).unwrap();
        fs::write(folder.join("a.dhatu"), "mine").unwrap();
        put_starter(&folder, &[("a.dhatu", b"1"), ("b.dhatu", b"1")]).unwrap();
        assert_eq!((read("a.dhatu"), read("b.dhatu")), (Some(b"mine".to_vec()), None));
        put_starter(&folder, &[("a.dhatu", b"2"), ("b.dhatu", b"2"), ("c.dhatu", b"2")]).unwrap();
        assert_eq!((read("a.dhatu"), read("b.dhatu"), read("c.dhatu")), (Some(b"2".to_vec()), None, Some(b"2".to_vec())));
        fs::remove_dir_all(folder).unwrap();
    }
}
