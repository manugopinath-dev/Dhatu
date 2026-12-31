//! Connects the screens to `companion-core`. Everything runs on the phone. Only `internet` uses the network, to get newer books.
use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use companion_core::updates::{hash_of, is_name, BookList};
use companion_core::{Companion, Date, Library, LibraryError, Parts, Reply, Towns, CREDIT};
use serde::Serialize;
use tauri::ipc::{Channel, InvokeBody, Request};
use tauri::{AppHandle, Manager, State};

mod internet;

include!(concat!(env!("OUT_DIR"), "/starter.rs"));

struct Talk(Mutex<Companion>);
impl Talk {
    fn lock(&self) -> MutexGuard<'_, Companion> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }
}

/// The key that new books have to be signed with. Its other half is only with the maker of the books.
const KEY: &str = include_str!("../../books.pub");

/// The list of books that was checked last. While it is locked, no other download can start.
#[derive(Default)]
struct Offer(Mutex<Option<BookList>>);
impl Offer {
    fn lock(&self) -> MutexGuard<'_, Option<BookList>> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }
}

/// A book on the internet that is different from the one on the phone.
#[derive(Serialize)]
struct Newer {
    file: String,
    title: String,
    size: u64,
    state: &'static str,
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
fn districts(talk: State<Talk>, state: String) -> Vec<String> {
    talk.lock().districts(&state)
}

#[tauri::command(async)]
fn villages(talk: State<Talk>, state: String, district: String) -> Vec<String> {
    talk.lock().villages(&state, &district)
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
        Ok(file) if file.len() == size => Ok(()),
        _ => Err("The book did not arrive in one piece. Please try again.".into()),
    };
    let placed = checked.and_then(|()| place(&folder(&app)?, &part, &name, &mut talk.lock()));
    if placed.is_err() {
        let _ = fs::remove_file(&part);
    }
    placed
}

/// Puts a complete file into the library, if the app can read it.
fn place(folder: &Path, part: &Path, name: &str, companion: &mut Companion) -> Answer<Shelf> {
    Library::default().add(part).map_err(text)?;
    let path = folder.join(name);
    // Windows can't replace a file that is open.
    companion.library.remove(name);
    let moved = fs::rename(part, &path).map_err(text);
    if path.exists() {
        companion.library.add(&path).map_err(text)?;
    }
    moved.and_then(|()| shelf_of(&companion.library).map_err(text))
}

/// Asks the internet for the list of books, and says which ones are different from those on the phone.
#[tauri::command(async)]
fn check_updates(app: AppHandle, offer: State<Offer>) -> Answer<Vec<Newer>> {
    let mut offer = offer.lock();
    let folder = folder(&app)?;
    let seen = folder.join(".list");
    let newest = fs::read_to_string(&seen).ok().and_then(|made| made.parse().ok()).unwrap_or(0);
    let list = BookList::read(&internet::list(internet::PLACE)?, KEY, newest)?;
    fs::write(seen, list.made.to_string()).map_err(text)?;
    let newer = newer(&folder, &list);
    *offer = Some(list);
    Ok(newer)
}

fn newer(folder: &Path, list: &BookList) -> Vec<Newer> {
    let known = fs::read_to_string(folder.join(MARK)).unwrap_or_default();
    let state = |file: &str, sha256: &str| match File::open(folder.join(file)).and_then(hash_of) {
        Ok(hash) if hash == sha256 => None,
        Ok(_) => Some("changed"),
        Err(_) if is_known(&known, file) => Some("removed"),
        Err(_) => Some("new"),
    };
    list.books.iter().filter_map(|book| Some(Newer { state: state(&book.file, &book.sha256)?, file: book.file.clone(), title: book.title.clone(), size: book.size })).collect()
}

/// Gets one book of the list that was checked last.
#[tauri::command(async)]
fn get_book(app: AppHandle, talk: State<Talk>, offer: State<Offer>, name: String, progress: Channel<f64>) -> Answer<Shelf> {
    let offer = offer.lock();
    let book = offer.as_ref().and_then(|list| list.books.iter().find(|book| book.file == name)).ok_or("Please check for updates first.")?;
    let folder = folder(&app)?;
    let part = folder.join("update.part");
    let placed = internet::book(internet::PLACE, book, &part, |done| drop(progress.send(done))).and_then(|()| place(&folder, &part, &name, &mut talk.lock()));
    if placed.is_err() {
        let _ = fs::remove_file(&part);
    } else {
        remember(&folder, &name).map_err(text)?;
    }
    placed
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

/// Lists the books that the app itself put into the library. One that is in it but not in the folder was removed by someone.
const MARK: &str = ".started";

fn is_known(mark: &str, name: &str) -> bool {
    mark.lines().any(|line| line.split(' ').next() == Some(name))
}

/// Notes a book from the internet, so that it stays away once someone removes it.
fn remember(folder: &Path, name: &str) -> std::io::Result<()> {
    let mark = fs::read_to_string(folder.join(MARK)).unwrap_or_default();
    if is_known(&mark, name) { Ok(()) } else { fs::write(folder.join(MARK), format!("{mark}{name} internet\n")) }
}

/// Puts the books that came with the app into the library, and again when an update of the app has another version of them.
/// A book that someone removed stays away.
fn put_starter(folder: &Path, starter: &[(&str, &[u8])]) -> std::io::Result<()> {
    let mark = folder.join(MARK);
    let before = fs::read_to_string(&mark).unwrap_or_default();
    // Books from the internet that don't come with the app stay in the mark.
    let mut now: String = before.lines().filter(|line| starter.iter().all(|(name, _)| !is_known(line, name))).map(|line| format!("{line}\n")).collect();
    for (name, bytes) in starter {
        let mut hash = DefaultHasher::new();
        bytes.hash(&mut hash);
        let line = format!("{name} {:x}", hash.finish());
        let path = folder.join(name);
        if !before.lines().any(|old| old == line) && (!is_known(&before, name) || path.exists()) {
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
            app.manage(Offer::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![shelf, say, towns, districts, villages, add_piece, finish_book, remove_book, check_updates, get_book])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}

#[cfg(test)]
mod tests {
    use super::{hash_of, is_known, newer, put_starter, remember, MARK};
    use companion_core::updates::{BookList, Listed};
    use std::fs;

    #[test]
    fn knows_which_books_are_new_changed_or_removed() {
        let folder = std::env::temp_dir().join(format!("companion-newer-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        put_starter(&folder, &[("same.dhatu", b"1"), ("changed.dhatu", b"0"), ("removed.dhatu", b"1")]).unwrap();
        fs::write(folder.join("got.dhatu"), "1").unwrap();
        remember(&folder, "got.dhatu").unwrap();
        for name in ["removed", "got"] {
            fs::remove_file(folder.join(format!("{name}.dhatu"))).unwrap();
        }
        // Opening the app again forgets neither.
        put_starter(&folder, &[("same.dhatu", b"1"), ("changed.dhatu", b"0"), ("removed.dhatu", b"1")]).unwrap();
        assert!(is_known(&fs::read_to_string(folder.join(MARK)).unwrap(), "got.dhatu"));
        let sha256 = hash_of(&b"1"[..]).unwrap();
        let books = ["same", "changed", "removed", "got", "new"].map(|name| Listed { file: format!("{name}.dhatu"), title: name.into(), size: 1, sha256: sha256.clone() });
        let found: Vec<_> = newer(&folder, &BookList { made: 1, books: books.into() }).into_iter().map(|book| (book.title, book.state)).collect();
        assert_eq!(found, [("changed", "changed"), ("removed", "removed"), ("got", "removed"), ("new", "new")].map(|(title, state)| (title.to_string(), state)));
        fs::remove_dir_all(folder).unwrap();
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
