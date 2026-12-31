use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Serialize;

use crate::question::Book;
use crate::spelling::{is_devanagari, is_tamil, popular, strip_marks};

/// The layout of the library file that this code reads. A file without a number is from before numbers existed.
const LAYOUT: &str = "1";

#[derive(Debug)]
pub enum LibraryError {
    /// The file isn't a library, or it is damaged.
    NotALibrary,
    /// The file is for a newer or older app.
    OtherLayout(String),
    Sqlite(rusqlite::Error),
}
impl std::fmt::Display for LibraryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotALibrary => f.write_str("This file is not a library that the app can read."),
            Self::OtherLayout(layout) => write!(f, "This library has layout {layout}, and the app reads layout {LAYOUT}. Please update the older of the two."),
            Self::Sqlite(error) => write!(f, "The library could not be read: {error}"),
        }
    }
}
impl std::error::Error for LibraryError {}
impl From<rusqlite::Error> for LibraryError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}
type Result<T> = std::result::Result<T, LibraryError>;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Verse {
    /// The file it is in. An id means something only inside one file.
    pub file: String,
    pub id: i64,
    /// Where it stands, for people to look it up.
    pub citation: String,
    /// Where the text itself comes from.
    pub source: String,
    pub original: String,
    pub english: Option<String>,
    pub hindi: Option<String>,
    pub tamil: Option<String>,
    /// Who translated it: a person, or the name of a model.
    pub translated_by: Option<String>,
    pub word_by_word: Option<String>,
    pub speaker: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Meaning {
    pub word: String,
    pub meaning: String,
}

/// The books on this phone. Each file holds one book, or a part of a large one.
#[derive(Default)]
pub struct Library {
    volumes: Vec<Volume>,
}

impl Library {
    /// Adds a file, in place of one with the same name.
    pub fn add(&mut self, path: &Path) -> Result<()> {
        let volume = Volume::open(path)?;
        self.remove(&volume.file);
        self.volumes.push(volume);
        self.volumes.sort_by(|a, b| a.file.cmp(&b.file));
        Ok(())
    }

    /// Closes a file.
    pub fn remove(&mut self, file: &str) {
        self.volumes.retain(|volume| volume.file != file);
    }

    pub fn is_empty(&self) -> bool {
        self.volumes.is_empty()
    }

    pub fn volumes(&self) -> impl Iterator<Item = &Volume> {
        self.volumes.iter()
    }

    /// A verse by its numbers, such as chapter 2 and verse 47 of the Gita. Without the last number, it is the first verse.
    pub fn verse(&self, book: Book, numbers: &[u32]) -> Result<Option<Verse>> {
        self.volumes.iter().find_map(|volume| volume.verse(book, numbers).transpose()).transpose()
    }

    /// The verse after or before another one in the same chapter.
    pub fn step(&self, from: &Verse, forward: bool) -> Result<Option<Verse>> {
        self.volumes.iter().find(|volume| volume.file == from.file).map_or(Ok(None), |volume| volume.step(from.id, forward))
    }

    /// What a word means. It can be typed as in English, with marks, or in Devanagari.
    pub fn meaning(&self, word: &str) -> Result<Vec<Meaning>> {
        let mut found: Vec<Meaning> = Vec::new();
        for volume in &self.volumes {
            let new = volume.meaning(word)?;
            found.extend(new.into_iter().filter(|new| !found.contains(new)).collect::<Vec<_>>());
        }
        found.sort_by_key(|meaning| std::cmp::Reverse(meaning.meaning.len()));
        found.truncate(3);
        Ok(found)
    }

    /// A verse by the name of its chapter in the file.
    pub fn cited(&self, file: &str, chapter: &str, n: i64) -> Result<Option<Verse>> {
        let Some(volume) = self.volumes.iter().find(|volume| volume.file == file) else { return Ok(None) };
        let id = volume.db.query_row("SELECT v.id FROM verse v JOIN chapter c ON c.id = v.chapter_id WHERE c.name = ? AND v.n = ? LIMIT 1", (chapter, n), |row| row.get(0));
        id.optional()?.map(|id| volume.by_id(id)).transpose()
    }

    /// The verses that fit a topic best, first the best one. `only` says which files to look in, unless the topic names a book.
    pub fn about(&self, book: Option<Book>, only: Option<&dyn Fn(&str) -> bool>, topic: &[String], limit: usize) -> Result<Vec<Verse>> {
        let (mut volumes, topic) = if book.is_none() { self.named(topic)? } else { (self.volumes.iter().collect(), topic.to_vec()) };
        if let Some(only) = only.filter(|_| volumes.len() == self.volumes.len()) {
            volumes.retain(|volume| only(&volume.file));
        }
        let mut best: Vec<(usize, &Volume, i64, f64)> = Vec::new();
        for volume in volumes {
            best.extend(volume.about(book, &topic, limit)?.into_iter().map(|(id, points)| (0, volume, id, points)));
        }
        if book.is_none() {
            // A translated book gets far more points than one that isn't yet, so every book has its turn: first the best verse of each.
            // "Rāmāyaṇa, Bā" and "Rāmāyaṇa, Ay" are one book.
            best.sort_by(|a, b| b.3.total_cmp(&a.3));
            let mut turns: HashMap<String, usize> = HashMap::new();
            for (turn, volume, ..) in &mut best {
                let title = volume.title()?;
                let next = turns.entry(title.split(',').next().unwrap_or_default().to_string()).or_default();
                *turn = *next;
                *next += 1;
            }
        }
        best.sort_by(|a, b| a.0.cmp(&b.0).then(b.3.total_cmp(&a.3)));
        // The Gita is a file of its own and a part of the Mahabharata.
        let mut seen = HashSet::new();
        let mut verses = Vec::new();
        for (_, volume, id, _) in best {
            let verse = volume.by_id(id)?;
            if seen.insert(verse.citation.clone()) {
                verses.push(verse);
            }
            if verses.len() == limit {
                break;
            }
        }
        Ok(verses)
    }

    /// The files whose title is in the topic, as in "yoga sutra mind", and the rest of the topic. Without a title, it is every file.
    pub(crate) fn named(&self, topic: &[String]) -> Result<(Vec<&Volume>, Vec<String>)> {
        let titles = self.volumes.iter().map(|volume| Ok((volume, keys(&volume.title()?)))).collect::<Result<Vec<_>>>()?;
        for size in (1..=topic.len().min(3)).rev() {
            for (at, typed) in topic.windows(size).enumerate() {
                let (plain, popular) = typed.iter().map(|word| keys(word)).reduce(|a, b| (join(&a.0, &b.0), join(&a.1, &b.1))).unwrap_or_default();
                let found: Vec<_> = titles.iter().filter(|(_, title)| is_title(&plain, &title.0) || is_title(&popular, &title.1)).map(|(volume, _)| *volume).collect();
                if !found.is_empty() {
                    let rest = [&topic[..at], &topic[at + size..]].concat();
                    return Ok((found, if rest.is_empty() { topic.to_vec() } else { rest }));
                }
            }
        }
        Ok((self.volumes.iter().collect(), topic.to_vec()))
    }
}

/// One file of the knowledge graph: an SQLite database that is only read.
pub struct Volume {
    /// The name of the file, such as `bhagavadgita.dhatu`.
    pub file: String,
    db: Connection,
}

impl Volume {
    fn open(path: &Path) -> Result<Self> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
        // Preparing them reads no rows, and fails when a table or column is missing.
        for needed in [
            "SELECT id, chapter_id, n, original, gloss, speaker, en, hi, ta, model FROM verse",
            "SELECT id, lemma, plain, popular, meaning FROM word",
            "SELECT id, text_id, name, pos FROM chapter",
            "SELECT id, name, plain, source FROM text",
            "SELECT verse_id FROM verse_concept JOIN concept ON concept_id = id WHERE plain = '' OR popular = ''",
            "SELECT rowid FROM search WHERE search MATCH 'a'",
        ] {
            db.prepare(needed).map_err(|_| LibraryError::NotALibrary)?;
        }
        let layout: Option<String> = db.query_row("SELECT value FROM info WHERE key = 'layout'", [], |row| row.get(0)).optional().map_err(|_| LibraryError::NotALibrary)?;
        match layout {
            Some(layout) if layout != LAYOUT => Err(LibraryError::OtherLayout(layout)),
            _ => Ok(Self { file: path.file_name().unwrap_or_default().to_string_lossy().into_owned(), db }),
        }
    }

    /// The name of the book, or of the first one if there are commentaries with it.
    pub fn title(&self) -> Result<String> {
        let title = self.db.query_row("SELECT value FROM info WHERE key = 'title'", [], |row| row.get(0)).optional()?;
        title.map_or_else(|| Ok(self.db.query_row("SELECT name FROM text LIMIT 1", [], |row| row.get(0))?), Ok)
    }

    /// How many verses there are.
    pub fn size(&self) -> Result<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM verse", [], |row| row.get(0))?)
    }

    /// Who made the texts and under which license. The app has to show it.
    pub fn credits(&self) -> Result<Vec<(String, String)>> {
        let mut find = self.db.prepare("SELECT key, value FROM info WHERE key IN ('source', 'tamil', 'license')")?;
        let rows = find.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    fn verse(&self, book: Book, numbers: &[u32]) -> Result<Option<Verse>> {
        let list = |from: &[u32]| from.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        let split = |size: usize| (list(&numbers[..size.min(numbers.len())]), numbers.get(size));
        let (chapter, verse) = match book {
            // The couplets count from 1 to 1330, whatever the chapter is.
            Book::Kural => {
                let id = self.db.query_row(
                    "SELECT v.id FROM verse v JOIN chapter c ON c.id = v.chapter_id JOIN text t ON t.id = c.text_id WHERE t.plain LIKE '%thirukkural%' AND v.n = ?",
                    [numbers.last()],
                    |row| row.get(0),
                );
                return id.optional()?.map(|id| self.by_id(id)).transpose();
            }
            Book::Gita => (format!("MBh, 6, BhaGī {}", numbers[0]), numbers.get(1)),
            Book::Mahabharata => with_verse("MBh, ", split(2)),
            Book::Rigveda => with_verse("ṚV, ", split(2)),
            Book::Ramayana => {
                const PARTS: [&str; 7] = ["Bā", "Ay", "Ār", "Ki", "Su", "Yu", "Utt"];
                let Some(part) = PARTS.get((numbers[0] as usize).wrapping_sub(1)) else { return Ok(None) };
                (format!("Rām, {part}, {}", numbers.get(1).unwrap_or(&1)), numbers.get(2))
            }
        };
        let id = self.db.query_row(
            "SELECT v.id FROM verse v JOIN chapter c ON c.id = v.chapter_id WHERE c.name = ?1 AND (v.n = ?2 OR (?2 IS NULL AND v.n > 0)) ORDER BY v.n LIMIT 1",
            (chapter, verse),
            |row| row.get(0),
        );
        id.optional()?.map(|id| self.by_id(id)).transpose()
    }

    fn step(&self, from: i64, forward: bool) -> Result<Option<Verse>> {
        let (sign, order) = if forward { (">", "ASC") } else { ("<", "DESC") };
        let sql = format!("SELECT v.id FROM verse v JOIN verse o ON o.id = ? AND v.chapter_id = o.chapter_id WHERE v.id {sign} o.id ORDER BY v.id {order} LIMIT 1");
        self.db.query_row(&sql, [from], |row| row.get(0)).optional()?.map(|id| self.by_id(id)).transpose()
    }

    fn meaning(&self, word: &str) -> Result<Vec<Meaning>> {
        let (plain, popular) = keys(word);
        let mut find = self.db.prepare_cached(
            "SELECT lemma, meaning FROM word WHERE (plain = ?1 OR popular = ?2) AND meaning <> '' ORDER BY length(meaning) DESC LIMIT 3",
        )?;
        let rows = find.query_map((plain, popular), |row| Ok(Meaning { word: row.get(0)?, meaning: row.get(1)? }))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// The verses that fit a topic best, with their points.
    fn about(&self, book: Option<Book>, topic: &[String], limit: usize) -> Result<Vec<(i64, f64)>> {
        let mut terms: Vec<String> = topic.to_vec();
        terms.extend(topic.iter().filter(|word| is_devanagari(word)).map(|word| dhatu::to_iast(word)));
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let wanted = terms.iter().map(|word| term(word)).collect::<Vec<_>>().join(" OR ");
        // English, Hindi, Tamil, word meanings, Sanskrit, names. The same as in `ask.py`.
        const RANK: &str = "bm25(search, 10.0, 10.0, 10.0, 3.0, 6.0, 6.0)";
        let inside = match book {
            None => String::new(),
            Some(book) => format!(" AND rowid IN (SELECT v.id FROM chapter c JOIN verse v ON v.chapter_id = c.id WHERE {})", inside(book)),
        };
        let mut find = self.db.prepare_cached(&format!("SELECT rowid, -{RANK} FROM search WHERE search MATCH ?{inside} ORDER BY {RANK} LIMIT 200"))?;
        let mut scores: HashMap<i64, f64> = find.query_map([wanted], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<std::result::Result<_, _>>()?;
        let top = scores.values().copied().fold(0.0, f64::max);
        // Verses that scholars marked with the topic itself count for more than verses that share a word with it.
        let mut marked = self.db.prepare_cached("SELECT vc.verse_id FROM concept c JOIN verse_concept vc ON vc.concept_id = c.id WHERE c.plain = ? OR c.popular = ?")?;
        for word in terms.iter().filter(|word| word.chars().count() > 2) {
            for id in marked.query_map(keys(word), |row| row.get::<_, i64>(0))? {
                scores.entry(id?).and_modify(|score| *score += 0.1 * top);
            }
        }
        let mut best: Vec<(i64, f64)> = scores.into_iter().collect();
        best.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        best.truncate(limit);
        Ok(best)
    }

    fn by_id(&self, id: i64) -> Result<Verse> {
        let mut find = self.db.prepare_cached(
            "SELECT t.name, c.name, v.n, t.source, v.original, v.en, v.hi, v.ta, v.model, v.gloss, w.lemma FROM verse v
             JOIN chapter c ON c.id = v.chapter_id JOIN text t ON t.id = c.text_id LEFT JOIN word w ON w.id = v.speaker WHERE v.id = ?",
        )?;
        let filled = |text: Option<String>| text.filter(|text| !text.is_empty());
        Ok(find.query_row([id], |row| {
            let (text, chapter, n): (String, String, i64) = (row.get(0)?, row.get(1)?, row.get(2)?);
            // Lines that have no number in the source are counted with negative ones.
            let place = if n < 0 { format!("passage {} (no verse number in the source)", -n) } else { format!("verse {n}") };
            Ok(Verse {
                file: self.file.clone(),
                id,
                citation: format!("{text}: {chapter}, {place}"),
                source: row.get(3)?,
                original: row.get(4)?,
                english: filled(row.get(5)?),
                hindi: filled(row.get(6)?),
                tamil: filled(row.get(7)?),
                translated_by: filled(row.get(8)?),
                word_by_word: filled(row.get(9)?),
                speaker: filled(row.get(10)?),
            })
        })?)
    }
}

fn with_verse<'a>(start: &str, (chapter, verse): (String, Option<&'a u32>)) -> (String, Option<&'a u32>) {
    (format!("{start}{chapter}"), verse)
}

/// The chapters of a book, for a question about that book only.
fn inside(book: Book) -> &'static str {
    match book {
        Book::Gita => "c.name LIKE 'MBh, 6, BhaGī %'",
        Book::Mahabharata => "c.text_id = (SELECT id FROM text WHERE plain = 'mahabharata')",
        Book::Ramayana => "c.text_id = (SELECT id FROM text WHERE plain = 'ramayana')",
        Book::Rigveda => "c.text_id = (SELECT id FROM text WHERE plain = 'rgveda')",
        Book::Kural => "c.text_id = (SELECT id FROM text WHERE plain LIKE '%thirukkural%')",
    }
}

/// Titles are one word in Sanskrit: "yoga sutra" is Yogasutra, and "katha upanishad" is Kathopanishad.
fn join(a: &str, b: &str) -> String {
    match (a.strip_suffix('a'), b.strip_prefix('u')) {
        (Some(a), Some(b)) => format!("{a}o{b}"),
        _ => format!("{a}{b}"),
    }
}

/// People add an ending, as in "yoga sutras". A very short title could be any word.
fn is_title(typed: &str, title: &str) -> bool {
    title.len() > 5 && typed.strip_prefix(title).is_some_and(|end| end.len() <= 2)
}

fn keys(word: &str) -> (String, String) {
    let roman = dhatu::to_iast(word);
    (strip_marks(&roman).to_lowercase(), popular(&roman))
}

/// Tamil and Hindi add endings to a word, so it matches on how it begins.
fn term(word: &str) -> String {
    let size = word.chars().count();
    if is_tamil(word) && size > 4 {
        let keep = ((size as f64 * 0.65).round() as usize).max(4);
        return format!("\"{}\"*", word.chars().take(keep).collect::<String>());
    }
    if is_devanagari(word) && size > 3 { format!("\"{word}\"*") } else { format!("\"{word}\"") }
}
