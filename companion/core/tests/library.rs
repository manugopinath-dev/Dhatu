//! A tiny library with the same layout as the real one.
use companion_core::{Companion, Date, Library, Parts, LibraryError, Reply};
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
    Ok(Companion::new(library, Some(Parts::starter())))
}

fn verses(companion: &mut Companion, text: &str) -> Vec<i64> {
    match companion.say(text).unwrap() {
        Reply::Verses { verses, .. } => verses.iter().map(|verse| verse.id).collect(),
        other => panic!("{text}: {other:?}"),
    }
}

#[test]
fn answers_with_verses_and_their_source() {
    let mut companion = companion("answers", &[""]).unwrap();
    let Reply::Verses { verses: found, .. } = companion.say("Gita 2.47").unwrap() else { panic!() };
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
    let Reply::Verses { verses: found, .. } = companion.say("what do the books say about yogasthah").unwrap() else { panic!() };
    let citations: Vec<_> = found.iter().map(|verse| verse.citation.as_str()).collect();
    assert!(citations.contains(&"Mahābhārata: MBh, 6, BhaGī 2, verse 48"), "{citations:?}");
    assert!(citations.contains(&"Mahābhārata: MBh, 6, BhaGī 2, passage 3 (no verse number in the source)"), "{citations:?}");
}

/// The Tirukkural was translated first, and had every answer for itself.
#[test]
fn every_book_has_its_turn_and_its_name() {
    let kural = "DELETE FROM verse WHERE id <> 4; DELETE FROM verse_concept; INSERT INTO info VALUES('title', 'Tirukkuṟaḷ');
        INSERT INTO verse SELECT 10 + value, 2, 400 + value, 'x' || value, '', '', NULL, 'Death, death and death.', NULL, NULL, 'G. U. Pope, 1886' FROM json_each('[1,2,3]');
        INSERT INTO search(rowid, en, hi, ta, gloss, sa, names) SELECT id, en, '', '', '', '', '' FROM verse WHERE id > 10;";
    let untranslated = |title: &str, original: &str| {
        format!("DELETE FROM verse; INSERT INTO info VALUES('title', '{title}'); UPDATE text SET name = '{title}' WHERE id = 1;
            INSERT INTO verse VALUES(20, 1, 1, '{original}', '', 'mṛtyuḥ=death; cittam=mind', NULL, NULL, NULL, NULL, NULL);
            INSERT INTO search(rowid, en, hi, ta, gloss, sa, names) VALUES(20, '', '', '', 'death mind', '', '');")
    };
    let (yoga, katha) = (untranslated("Yogasūtra", "yoga"), untranslated("Kaṭhopaniṣad", "katha"));
    let mut companion = companion("turns", &[kural, &yoga, &katha]).unwrap();
    let mut books = |text: &str| -> Vec<String> {
        let Reply::Verses { verses, .. } = companion.say(text).unwrap() else { panic!("{text}") };
        verses.into_iter().map(|verse| verse.original).collect()
    };
    let all = books("What is said about death?");
    assert!(all.len() == 3 && all.iter().any(|verse| verse.starts_with('x')) && all.contains(&"yoga".into()) && all.contains(&"katha".into()), "{all:?}");
    for text in ["What does the Yoga Sutra say about death?", "what do the yoga sutras say about the mind", "योग सूत्र में मृत्यु death के बारे में बताओ"] {
        assert_eq!(books(text), ["yoga"], "{text}");
    }
    for text in ["What does the Katha Upanishad say about death?", "kathopanisad on death", "कठोपनिषद death"] {
        assert_eq!(books(text), ["katha"], "{text}");
    }
}

#[test]
fn knows_words_and_commands() {
    let mut companion = companion("words", &[""]).unwrap();
    let Reply::Meaning { meanings } = companion.say("what does krodha mean").unwrap() else { panic!() };
    assert_eq!(meanings[0].meaning, "anger");
    let Reply::Command { decision, .. } = companion.say("turn on the kitchen light").unwrap() else { panic!() };
    assert_eq!(decision.tool.as_deref(), Some("switch_on"));
    let Reply::Command { decision, .. } = companion.say("don't turn on the kitchen light").unwrap() else { panic!() };
    assert_eq!(decision.action, dhatu::Action::Stop);
}

#[test]
fn refuses_files_it_cannot_read() {
    assert!(companion("layout", &["INSERT INTO info VALUES('layout', '1');"]).is_ok());
    assert!(matches!(companion("newer", &["INSERT INTO info VALUES('layout', '2');"]), Err(LibraryError::OtherLayout(_))));
    assert!(matches!(companion("broken", &["DROP TABLE word;"]), Err(LibraryError::NotALibrary)));
}

/// Subjects and calculations go by the name of the file.
fn shelf(name: &str, files: &[(&str, &str)]) -> Companion {
    let folder = std::env::temp_dir().join(format!("companion-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let mut library = Library::default();
    for (file, changes) in files {
        let path = folder.join(file);
        Connection::open(&path).unwrap().execute_batch(&format!("{TINY}{changes}")).unwrap();
        library.add(&path).unwrap();
    }
    std::fs::remove_dir_all(folder).unwrap();
    Companion::new(library, None)
}

#[test]
fn opens_a_subject_and_stays_with_it() {
    let astrology = "UPDATE text SET name = 'Ṭikanikayātrā' WHERE id = 1; UPDATE verse SET n = n + 1000;";
    let mut companion = shelf("subjects", &[("tikanikayatra.dhatu", astrology), ("other.dhatu", "")]);
    let files = |companion: &mut Companion, text: &str| -> Vec<String> {
        let Reply::Verses { verses, .. } = companion.say(text).unwrap() else { panic!("{text}") };
        verses.into_iter().map(|verse| verse.file).collect()
    };
    assert!(files(&mut companion, "what is said about anger").contains(&"other.dhatu".into()));
    // Once, without a switch.
    assert!(files(&mut companion, "what does astrology say about anger").iter().all(|file| file == "tikanikayatra.dhatu"));
    assert_eq!(companion.subject(), None);
    for text in ["Do you know astrology?", "switch to astrology", "क्या आप ज्योतिष जानते हैं", "ஜோதிடம் தெரியுமா"] {
        let Reply::Subject { title, books, note, .. } = companion.say(text).unwrap() else { panic!("{text}") };
        assert_eq!((title.as_str(), books.len(), note.is_some()), ("Astrology", 1, true), "{text}");
    }
    assert!(files(&mut companion, "what is said about anger").iter().all(|file| file == "tikanikayatra.dhatu"));
    // A book that isn't on the phone changes nothing.
    assert!(matches!(companion.say("do you know ayurveda").unwrap(), Reply::Subject { books, .. } if books.is_empty()));
    assert_eq!(companion.subject(), Some("Astrology"));
    assert!(matches!(companion.say("all books").unwrap(), Reply::Everything));
    assert!(files(&mut companion, "what is said about anger").contains(&"other.dhatu".into()));
}

#[test]
fn works_out_what_the_book_tells() {
    let book = "UPDATE chapter SET name = 'SūrSiddh, 1' WHERE id = 1; UPDATE verse SET n = 59, original = 'yojanāni śatāny aṣṭau' WHERE id = 1;";
    let mut companion = shelf("works", &[("suryasiddhanta.dhatu", book)]);
    let Reply::Calculation { worked, .. } = companion.say("How big is the Earth?").unwrap() else { panic!() };
    assert_eq!(worked.answer, "The Earth is 5,059 yojanas around.");
    assert_eq!(worked.lines[0].original.as_deref(), Some("yojanāni śatāny aṣṭau"));
    assert!(matches!(companion.say("calculate the tithi").unwrap(), Reply::Problem { .. }), "it doesn't know today");
    companion.today = Date::read("2026-12-31");
    for (text, answer) in [
        ("what is the tithi today", "On 31 December 2026 the tithi is Krishna Ashtami."),
        ("calculate the weekday of 15 August 1947", "15 August 1947 is a Friday."),
        ("which weekday was 15/8/1947", "15 August 1947 is a Friday."),
        ("which weekday is tomorrow", "1 January 2027 is a Friday."),
        ("My dateof birth is 20th Feb 1990, what is my sunsign", "On 20 February 1990 the Sun is in Kumbha (Aquarius). That is the Indian sign. The Western sign is Pisces."),
        ("my birthday is Feb 20th, 1990. what is my sun sign", "On 20 February 1990 the Sun is in Kumbha (Aquarius). That is the Indian sign. The Western sign is Pisces."),
        ("இன்று நட்சத்திரம் என்ன", "On 31 December 2026 the Moon is in Hasta."),
    ] {
        let Reply::Calculation { worked, .. } = companion.say(text).unwrap() else { panic!("{text}") };
        assert_eq!(worked.answer, answer, "{text}");
    }
    assert!(matches!(companion.say("what is my sunsign").unwrap(), Reply::Problem { .. }), "today is not the birthday");
    assert!(matches!(companion.say("nakshatra on 31 February 2020").unwrap(), Reply::Problem { .. }));
    assert!(!matches!(companion.say("what do the books say about the earth's size").unwrap(), Reply::Calculation { .. }));
    let Reply::Calculation { worked, .. } = companion.say("my horoscope, born 20/2/1990 at 5:30 am in Madurai").unwrap() else { panic!() };
    assert!(worked.answer.starts_with("20 February 1990, 5:30 am Indian time, Madurai\nRising sign: "), "{}", worked.answer);
    let Reply::Calculation { worked, .. } = companion.say("my birth chart 20 Feb 1990").unwrap() else { panic!() };
    assert!(!worked.answer.contains("Rising"), "there is no time and no place");
    for text in ["my lagna for 20 Feb 1990", "my lagna for 20 Feb 1990 at 5 am", "nakshatra on 20 Feb 1990 at 27:10"] {
        assert!(matches!(companion.say(text).unwrap(), Reply::Problem { .. }), "{text}");
    }
    // Without the book there is no source, so there is no number.
    assert!(!matches!(shelf("none", &[("other.dhatu", "")]).say("How big is the Earth?").unwrap(), Reply::Calculation { .. }));
}

/// A birthday and "astrology" gave a verse about healthy cattle, because the dictionary has "birth" in the word for kinds of cattle.
#[test]
fn draws_a_chart_when_astrology_is_asked_about_a_person() {
    let book = "UPDATE chapter SET name = 'SūrSiddh, 1' WHERE id = 1;";
    let cattle = "UPDATE verse SET original = 'sarvā gojātayaḥ', gloss = 'go=an ox; jātayaḥ=birth' WHERE id = 1; INSERT INTO search(rowid, en, hi, ta, gloss, sa, names) VALUES(90, '', '', '', 'an ox birth', '', '');
        INSERT INTO verse VALUES(90, 1, 90, 'sarvā gojātayaḥ', '', 'jātayaḥ=birth', NULL, NULL, NULL, NULL, NULL);";
    let new = || {
        let mut companion = shelf("person", &[("suryasiddhanta.dhatu", book), ("krishiparashara.dhatu", cattle)]);
        companion.today = Date::read("2026-12-31");
        companion
    };
    for text in [
        "My date of birth is 19 june 1989 , I am a female born in Odisha. What does astrology say about me.",
        "I was born on 19/6/1989, tell me my astrology",
        "मेरा जन्म 19/6/1989 को हुआ, ज्योतिष मेरे बारे में क्या कहता है",
        "born 19 June 1989, what does jyotish say",
    ] {
        let Reply::Calculation { worked, .. } = new().say(text).unwrap() else { panic!("{text}") };
        for line in ["19 June 1989\n", "Sun: Mithuna", "Moon: Dhanus (Sagittarius) (Mula)"] {
            assert!(worked.answer.contains(line), "{text}: {line} in {}", worked.answer);
        }
        assert!(!worked.answer.contains("Rising"));
        assert!(worked.note.unwrap().contains("Add the time and an Indian city"));
    }
    let Reply::Calculation { worked, .. } = new().say("I was born on 19 June 1989 at 5:30 am in Cuttack, what does astrology say about me").unwrap() else { panic!() };
    assert!(worked.answer.contains("Cuttack\nRising sign: "), "{}", worked.answer);
    // Without a birthday there is no chart, and today is nobody's birthday.
    for text in ["What does astrology say about me?", "what does astrology say about me today", "my horoscope", "my horoscope today"] {
        assert!(matches!(new().say(text).unwrap(), Reply::Problem { message, form: Some(form) } if message == "When were you born?" && form.date.is_none() && form.states.len() == 36), "{text}");
    }
    // The birthday can come after the subject.
    let mut companion = new();
    assert!(matches!(companion.say("can you teach me astrology").unwrap(), Reply::Subject { .. }));
    assert!(matches!(companion.say("I was born on 19 June 1989").unwrap(), Reply::Calculation { .. }));
    assert!(matches!(companion.say("what does astrology say about birth").unwrap(), Reply::Verses { .. }));
}

/// People choose a date, a time and a city, and the app writes the next question.
#[test]
fn offers_choices_that_it_understands() {
    let book = "UPDATE chapter SET name = 'SūrSiddh, 1' WHERE id = 1;";
    let mut companion = shelf("choices", &[("suryasiddhanta.dhatu", book)]);
    companion.parts = Some(Parts::starter());
    companion.today = Date::read("2026-12-31");
    let Reply::Problem { form: Some(form), .. } = companion.say("my lagna, born on 19 June 1989 at 5:30 am").unwrap() else { panic!() };
    assert_eq!((form.date, form.time, form.place, form.needs.len()), (Some([1989, 6, 19]), Some(330), None, 2));
    let Reply::Problem { form: Some(form), .. } = companion.say("my birth chart 31 February 1990, Puri").unwrap() else { panic!() };
    assert_eq!((form.date, form.place.as_ref()), (None, Some(&["Odisha".to_string(), "Puri".to_string()])));
    // Towns from every state, by the name in the list.
    for state in &form.states {
        let towns = companion.towns(state);
        for town in towns.large.iter().chain(towns.all.iter().step_by(60)) {
            let Reply::Calculation { worked, form: None, more, .. } = companion.say(&format!("{}: 19 June 1989, 5:30 am, {town}, {state}", form.does)).unwrap() else { panic!("{town}, {state}") };
            assert!(worked.answer.contains("Rising sign: "), "{}", worked.answer);
            assert_eq!(more.len(), 5, "{town}, {state}");
        }
    }
    let Reply::Calculation { more, .. } = companion.say("Birth chart: 19 June 1989, 5:30 am, Puri").unwrap() else { panic!() };
    let starts = ["On 19 June 1989 at 5:30 am Indian time in Puri the rising", "On 19 June 1989 the Moon is in Dhanus", "On 19 June 1989 the Moon is in Mula", "On 19 June 1989 the Sun", "Born on 19 June 1989"];
    for (one, start) in more.iter().zip(starts) {
        let Reply::Calculation { worked, .. } = companion.say(&one.ask).unwrap() else { panic!("{}", one.ask) };
        assert!(worked.answer.starts_with(start), "{}: {}", one.ask, worked.answer);
    }
    // Without a time and a city, a chart offers to add them, and nothing that needs them.
    let Reply::Calculation { more, form: Some(form), .. } = companion.say("Birth chart: 19 June 1989").unwrap() else { panic!() };
    assert_eq!((more.len(), form.date), (4, Some([1989, 6, 19])));
    let Reply::Calculation { more, form: None, .. } = companion.say("What is the nakshatra today?").unwrap() else { panic!() };
    assert!(more.is_empty());
    assert!(matches!(companion.say("Birth chart: 19 June 1989, 5:30 am, Kurali, Punjab").unwrap(), Reply::Calculation { form: None, .. }), "it isn't the Kural");
    // The other forms.
    for (text, start) in [("Karana, a half day of the Moon: 1 May 2020", "On 1 May 2020 the karana"), ("Tithi, the lunar day: 1 May 2020", "On 1 May 2020 the tithi"), ("Name of the year, of 60: 1 May 2020", "On 1 May 2020 the year"), ("Length of the day in a city: 1 May 2020, Puri", "On 1 May 2020 the day in Puri")] {
        let Reply::Calculation { worked, .. } = companion.say(text).unwrap() else { panic!("{text}") };
        assert!(worked.answer.starts_with(start), "{}", worked.answer);
    }
    assert!(matches!(companion.say("my horoscope today, born on 19 June 1989").unwrap(), Reply::Calculation { .. }));
}
