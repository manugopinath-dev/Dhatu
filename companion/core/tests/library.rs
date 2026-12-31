//! A tiny library with the same layout as the real one.
use companion_core::{Companion, Library, LibraryError, Reply};
use rusqlite::Connection;

const TINY: &str = "
CREATE TABLE info(key TEXT PRIMARY KEY, value TEXT);
CREATE TABLE text(id INTEGER PRIMARY KEY, name TEXT, plain TEXT, period INTEGER, lang TEXT, source TEXT);
CREATE TABLE chapter(id INTEGER PRIMARY KEY, text_id INTEGER, name TEXT, pos INTEGER);
CREATE TABLE verse(id INTEGER PRIMARY KEY, chapter_id INTEGER, n INTEGER, original TEXT, words TEXT, gloss TEXT, speaker INTEGER, en TEXT, hi TEXT, ta TEXT, model TEXT);
CREATE TABLE word(id INTEGER PRIMARY KEY, lemma TEXT, plain TEXT, popular TEXT, grammar TEXT, meaning TEXT);
CREATE TABLE concept(id INTEGER PRIMARY KEY, name TEXT, plain TEXT, popular TEXT, note TEXT);
CREATE TABLE verse_concept(concept_id INTEGER, verse_id INTEGER, checked INTEGER, PRIMARY KEY(concept_id, verse_id)) WITHOUT ROWID;
CREATE VIRTUAL TABLE search USING fts5(en, hi, ta, gloss, sa, names, content='', tokenize=\"porter unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'\");
INSERT INTO text VALUES(1, 'Mahābhārata', 'mahabharata', NULL, 'sa', 'DCS, CC BY 4.0'), (2, 'Tirukkuṟaḷ (Thirukkural)', 'tirukkural (thirukkural)', NULL, 'ta', 'CC0');
INSERT INTO chapter VALUES(1, 1, 'MBh, 6, BhaGī 2', 1), (2, 2, '40, Learning', 40), (3, 1, 'MBh, 1, 1', 0);
INSERT INTO word VALUES(1, 'karman', 'karman', 'karman', '', 'act, action'), (2, 'krodha', 'krodha', 'krodha', '', 'anger');
INSERT INTO verse VALUES
 (1, 1, 47, 'karmaṇyevādhikāraste', '', 'karmaṇi=act', NULL, 'You have a right to the work alone.', NULL, NULL, 'a model'),
 (2, 1, 48, 'yogasthaḥ kuru karmāṇi', '', '', NULL, NULL, NULL, NULL, NULL),
 (3, 1, 62, 'saṅgāt saṃjāyate kāmaḥ kāmāt krodho ''bhijāyate', '', 'krodhaḥ=anger', NULL, 'From desire comes anger.', NULL, NULL, 'a model'),
 (4, 2, 391, 'கற்க கசடறக் கற்பவை', '', 'Learning; கல்வி', NULL, 'So learn that you may learning gain.', NULL, NULL, 'G. U. Pope, 1886'),
 (5, 3, 1, 'krodha', '', 'anger', NULL, 'Anger, anger, anger.', NULL, NULL, 'a model');
INSERT INTO search(rowid, en, hi, ta, gloss, sa, names) SELECT id, coalesce(en, ''), '', '', gloss, original, CASE id WHEN 3 THEN 'kama krodha' ELSE '' END FROM verse;
";

/// Each change makes one more file.
fn companion(name: &str, changes: &[&str]) -> Result<Companion, LibraryError> {
    let mut library = Library::default();
    for (i, change) in changes.iter().enumerate() {
        let path = std::env::temp_dir().join(format!("companion-{}-{name}-{i}.dhatu", std::process::id()));
        let _ = std::fs::remove_file(&path);
        Connection::open(&path).unwrap().execute_batch(&format!("{TINY}{change}")).unwrap();
        let added = library.add(&path);
        let _ = std::fs::remove_file(&path);
        added?;
    }
    let skill = dhatu::unpack_skill(include_str!("../../../examples/devices.skill.txt").trim_end()).unwrap();
    Ok(Companion::new(library, Some(skill)))
}

fn verses(companion: &mut Companion, text: &str) -> Vec<i64> {
    match companion.say(text).unwrap() {
        Reply::Verses { verses } => verses.iter().map(|verse| verse.id).collect(),
        other => panic!("{text}: {other:?}"),
    }
}

#[test]
fn answers_with_verses_and_their_source() {
    let mut companion = companion("answers", &[""]).unwrap();
    let Reply::Verses { verses: found } = companion.say("Gita 2.47").unwrap() else { panic!() };
    assert_eq!(found[0].citation, "Mahābhārata: MBh, 6, BhaGī 2, verse 47");
    assert_eq!(found[0].translated_by.as_deref(), Some("a model"));
    assert_eq!(verses(&mut companion, "next verse"), [2]);
    assert_eq!(verses(&mut companion, "அடுத்த ஸ்லோகம்"), [3]);
    assert!(matches!(companion.say("next verse").unwrap(), Reply::Nothing));
    assert_eq!(verses(&mut companion, "kural 391"), [4]);
    // Only the book that was asked for, although another verse has more anger in it.
    assert_eq!(verses(&mut companion, "What does the Gita say about anger?"), [3]);
    assert_eq!(verses(&mut companion, "गीता में क्रोध के बारे में बताओ"), [3]);
    assert!(matches!(companion.say("What do the books say about \" OR quotes*?").unwrap(), Reply::Nothing));
    assert!(matches!(companion.say("Gita 99.1").unwrap(), Reply::Nothing));
}

#[test]
fn searches_several_files_and_shows_a_verse_once() {
    let more = "UPDATE verse SET n = -3 WHERE id = 2; DELETE FROM verse WHERE id IN (1, 4);";
    let mut companion = companion("several", &["", more]).unwrap();
    assert_eq!(verses(&mut companion, "What does the Gita say about anger?"), [3]);
    assert_eq!(verses(&mut companion, "kural 391"), [4]);
    let Reply::Verses { verses: found } = companion.say("what do the books say about yogasthah").unwrap() else { panic!() };
    let citations: Vec<_> = found.iter().map(|verse| verse.citation.as_str()).collect();
    assert!(citations.contains(&"Mahābhārata: MBh, 6, BhaGī 2, verse 48"), "{citations:?}");
    assert!(citations.contains(&"Mahābhārata: MBh, 6, BhaGī 2, passage 3 (no verse number in the source)"), "{citations:?}");
}

#[test]
fn knows_words_and_commands() {
    let mut companion = companion("words", &[""]).unwrap();
    let Reply::Meaning { meanings } = companion.say("what does krodha mean").unwrap() else { panic!() };
    assert_eq!(meanings[0].meaning, "anger");
    let Reply::Command { decision } = companion.say("turn on the kitchen light").unwrap() else { panic!() };
    assert_eq!(decision.tool.as_deref(), Some("lights_on"));
    let Reply::Command { decision } = companion.say("don't turn on the kitchen light").unwrap() else { panic!() };
    assert_eq!(decision.action, dhatu::Action::Stop);
}

#[test]
fn refuses_files_it_cannot_read() {
    assert!(companion("layout", &["INSERT INTO info VALUES('layout', '1');"]).is_ok());
    assert!(matches!(companion("newer", &["INSERT INTO info VALUES('layout', '2');"]), Err(LibraryError::OtherLayout(_))));
    assert!(matches!(companion("broken", &["DROP TABLE word;"]), Err(LibraryError::NotALibrary)));
}
