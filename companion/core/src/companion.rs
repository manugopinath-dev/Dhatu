use dhatu::{decide, Action, Decision};
use serde::Serialize;

use crate::calculate::{clock, Calculation, Calculations, Date, Place, When, Worked};
use crate::library::{Library, LibraryError, Meaning, Verse};
use crate::parts::{Parts, Uses};
use crate::question::{is_empty, number_of, understand, Question};
use crate::spelling::words;
use crate::subject::Subject;

const VERSES: usize = 3;
/// What people say to open a book, next to words that mean nothing on their own.
const OPEN: [&str; 27] = ["आप", "तुम", "switch", "go", "let", "lets", "us", "s", "talk", "learn", "start", "use", "change", "now", "help", "skill", "ask", "जानते", "जानती", "पता", "आता", "सिखाओ", "खोलो", "தெரியுமா", "உனக்கு", "திற", "கற்பி"];
/// What people say when they want a number and not a verse.
const CALCULATE: [&str; 12] = ["calculate", "compute", "work", "find", "my", "current", "how", "which", "where", "गणना", "कितना", "கணக்கிடு"];

/// How people speak of themselves, and of a birth. Hindi and Tamil put endings after them.
const OWN: [&str; 9] = ["my", "मेरा", "मेरी", "मेरे", "मुझ", "என்", "எனது", "என்னை", "என்னைப்"];
const BIRTH: [&str; 9] = ["born", "birth", "birthday", "birthdate", "dob", "जन्म", "जन्मतिथि", "பிறந்த", "பிறந்தேன்"];
const ASTROLOGY: &str = "Astrology";

/// What the app shows for a sentence.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Reply {
    /// Verses that answer the question, first the best one.
    Verses { verses: Vec<Verse>, note: Option<String> },
    Meaning { meanings: Vec<Meaning> },
    /// The conversation is now about these books. Without books, the phone has none on it.
    Subject { title: String, note: Option<String>, books: Vec<OpenBook>, asks: Vec<Ask> },
    /// Every book counts again.
    Everything,
    /// A number that a book tells how to work out.
    Calculation { title: String, worked: Worked },
    /// The question can't be worked out as it is.
    Problem { message: String },
    /// Something for the board to do.
    Command { decision: Decision, does: String, uses: Option<Uses> },
    /// The library has nothing on it.
    Nothing,
    /// It is a question for the library, and there is none on this phone yet.
    NoLibrary,
}

#[derive(Debug, Serialize)]
pub struct OpenBook {
    pub title: String,
    pub verses: i64,
}
/// Something the books can work out, and how to ask for it.
#[derive(Debug, Serialize)]
pub struct Ask {
    pub does: String,
    pub ask: String,
}

/// Holds one conversation.
pub struct Companion {
    pub library: Library,
    /// What the board can do.
    pub parts: Option<Parts>,
    /// The verse that "the next one" starts from.
    last: Option<Verse>,
    /// Today on this phone. Without it, a calculation needs a date.
    pub today: Option<Date>,
    calculations: Vec<Calculations>,
    places: Vec<Place>,
    subjects: Vec<Subject>,
    /// What the conversation is about: a place in `subjects`.
    open: Option<usize>,
}

impl Companion {
    pub fn new(library: Library, parts: Option<Parts>) -> Self {
        Self { library, parts, last: None, today: None, calculations: Calculations::starter(), places: Place::starter(), subjects: Subject::starter(), open: None }
    }

    pub fn say(&mut self, text: &str) -> Result<Reply, LibraryError> {
        let (question, is_for_library) = understand(text);
        if !is_for_library {
            // Only a sure command counts. The board should never act on a guess.
            if let Some(parts) = &self.parts {
                let decision = decide(&parts.skill, text);
                let tool = decision.tool.as_deref().and_then(|name| parts.tool(name));
                if let (Action::Call | Action::Stop, Some(tool)) = (decision.action, tool) {
                    return Ok(Reply::Command { does: tool.does.clone(), uses: tool.uses, decision });
                }
            }
        }
        if self.library.is_empty() {
            return Ok(Reply::NoLibrary);
        }
        let list = words(text);
        // "What does astrology say about me" asks for a chart, and doesn't open the books.
        if !self.is_own_chart(&list, false) {
            if let Some(reply) = self.switch(&list)? {
                return Ok(reply);
            }
        }
        if let Some(reply) = self.calculate(text, &question)? {
            return Ok(reply);
        }
        let library = &self.library;
        let verses = match question {
            Question::Numbered { book, numbers } => library.verse(book, &numbers)?.into_iter().collect(),
            Question::Step { forward } => self.last.as_ref().map(|last| library.step(last, forward)).transpose()?.flatten().into_iter().collect(),
            Question::Meaning { word } => {
                let meanings = library.meaning(&word)?;
                if !meanings.is_empty() {
                    return Ok(Reply::Meaning { meanings });
                }
                self.about(None, &[word])?
            }
            Question::About { book, topic } => self.about(book, &topic)?,
        };
        let Some(first) = verses.first() else { return Ok(Reply::Nothing) };
        self.last = Some(first.clone());
        let note = self.subjects.iter().filter(|subject| verses.iter().any(|verse| subject.has(&verse.file))).find_map(|subject| subject.note.clone());
        Ok(Reply::Verses { verses, note })
    }

    /// The title of what the conversation is about.
    pub fn subject(&self) -> Option<&str> {
        self.open.map(|at| self.subjects[at].title.as_str())
    }

    fn about(&self, book: Option<crate::question::Book>, topic: &[String]) -> Result<Vec<Verse>, LibraryError> {
        // "What does astrology say about rain" is about astrology once, without a switch.
        let once = self.subjects.iter().find_map(|subject| Some((subject, subject.without(topic).filter(|rest| !rest.is_empty())?)));
        let (subject, topic) = match once {
            Some((subject, rest)) if book.is_none() => (Some(subject), rest),
            _ => (self.open.map(|at| &self.subjects[at]), topic.to_vec()),
        };
        if let (Some(subject), None) = (subject, book) {
            let verses = self.library.about(None, Some(&|file| subject.has(file)), &topic, VERSES)?;
            if !verses.is_empty() {
                return Ok(verses);
            }
        }
        self.library.about(book, None, &topic, VERSES)
    }

    /// "Do you know astrology", "switch to the Ramayana", "what is ayurveda" or only "astronomy".
    fn switch(&mut self, list: &[String]) -> Result<Option<Reply>, LibraryError> {
        let is_all = ["all", "every", "everything"].iter().any(|all| list.iter().any(|word| word == all)) && list.iter().all(|word| ["books", "book"].contains(&word.as_str()) || is_filler(word));
        if is_all {
            self.open = None;
            return Ok(Some(Reply::Everything));
        }
        let mut found = None;
        for (at, subject) in self.subjects.iter().enumerate() {
            if subject.without(list).is_some_and(|rest| rest.iter().all(|word| is_filler(word))) {
                found = Some(at);
                break;
            }
        }
        let Some(at) = found else { return Ok(None) };
        let subject = &self.subjects[at];
        let mut books = Vec::new();
        for volume in self.library.volumes().filter(|volume| subject.has(&volume.file)) {
            books.push(OpenBook { title: volume.title()?, verses: volume.size()? });
        }
        let mut tools: Vec<_> = self.usable().filter(|all| subject.has(&all.book)).flat_map(|all| &all.tools).filter(|tool| tool.only.is_empty() || tool.only.contains(&subject.title)).collect();
        // First what only this subject has.
        tools.sort_by_key(|tool| tool.only.is_empty());
        let asks = tools.iter().map(|tool| Ask { does: tool.does.clone(), ask: tool.ask.clone() }).collect();
        let reply = Reply::Subject { title: subject.title.clone(), note: subject.note.clone(), books, asks };
        if matches!(&reply, Reply::Subject { books, .. } if !books.is_empty()) {
            self.open = Some(at);
        }
        Ok(Some(reply))
    }

    /// Only with the book on the phone, because every step shows its verse.
    fn usable(&self) -> impl Iterator<Item = &Calculations> {
        self.calculations.iter().filter(|all| self.library.volumes().any(|volume| volume.file == all.book))
    }

    /// "I was born on 19 June 1989, what does astrology say about me" is about a birth chart, although nobody says "chart".
    fn is_own_chart(&self, list: &[String], has_date: bool) -> bool {
        let has = |names: &[&str]| list.iter().any(|word| names.contains(&word.as_str()));
        let is_own = has(&OWN) || list.windows(2).any(|pair| pair[0] == "about" && ["me", "myself"].contains(&pair[1].as_str()));
        let is_birth = has_date && has(&BIRTH);
        let is_named = self.subjects.iter().any(|subject| subject.title == ASTROLOGY && subject.without(list).is_some());
        if is_named { is_own || is_birth } else { is_birth && self.subject() == Some(ASTROLOGY) }
    }

    fn calculate(&self, text: &str, question: &Question) -> Result<Option<Reply>, LibraryError> {
        let (time, text) = clock(text);
        let list = &words(&text)[..];
        let numbers: Vec<_> = list.iter().map(|word| number_of(word)).collect();
        let today = self.today.unwrap_or(Date { year: 2000, month: 1, day: 1 });
        let date = Date::find(list, &numbers, today);
        let mut when = When { date: today, time: time.as_ref().and_then(|time| time.as_ref().ok()).copied(), place: self.places.iter().find(|place| place.is_in(list)) };
        let is_own_chart = self.is_own_chart(list, date.is_some());
        let mut found: Option<(&Calculations, &Calculation)> = self.usable().find_map(|all| Some((all, all.find(list, &when)?)));
        if found.is_none() && is_own_chart {
            found = self.usable().find_map(|all| Some((all, all.find(&["horoscope".into()], &when)?)));
        }
        let Some((all, tool)) = found else { return Ok(None) };
        let wants_number = is_own_chart || date.is_some() || list.iter().any(|word| CALCULATE.contains(&word.as_str()));
        // "What does the Gita say about the moon" and "what does tithi mean" are for the verses and the dictionary.
        if !wants_number || matches!(question, Question::About { book: Some(_), .. } | Question::Numbered { .. }) {
            return Ok(None);
        }
        if let Some(Err(message)) = time {
            return Ok(Some(Reply::Problem { message }));
        }
        let is_birthday = |date: &Date| self.today.is_none_or(|today| (date.year, date.month, date.day) < (today.year, today.month, today.day));
        when.date = match date {
            Some(Err(message)) => return Ok(Some(Reply::Problem { message })),
            Some(Ok(date)) if !(is_own_chart && tool.only.iter().any(|only| only == ASTROLOGY)) || is_birthday(&date) => date,
            // "My sun sign" is about a birthday, never about today. "My horoscope today" needs the birthday too.
            found if tool.date && (found.is_some() || is_own_chart || list.iter().any(|word| OWN.contains(&word.as_str()))) => {
                return Ok(Some(Reply::Problem { message: "Please add your date of birth, such as 15 August 1947.".into() }));
            }
            _ if tool.date && self.today.is_none() => return Ok(Some(Reply::Problem { message: format!("Please say for which date, as in \"{}\".", tool.ask) })),
            _ => today,
        };
        if tool.needs.iter().any(|need| !when.has(need)) {
            let needs = tool.needs.join(" and the ");
            return Ok(Some(Reply::Problem { message: format!("Please add the {needs}, as in \"{}\". I know the larger cities of India.", tool.ask) }));
        }
        let mut worked = match all.work(tool, &when) {
            Ok(worked) => worked,
            Err(message) => return Ok(Some(Reply::Problem { message })),
        };
        for line in &mut worked.lines {
            let verse = line.verse.as_ref().map(|(chapter, n)| self.library.cited(&all.book, chapter, *n)).transpose()?.flatten();
            (line.citation, line.original) = verse.map(|verse| (verse.citation, verse.original)).unzip();
        }
        Ok(Some(Reply::Calculation { title: all.title.clone(), worked }))
    }
}

fn is_filler(word: &str) -> bool {
    is_empty(word) || OPEN.contains(&word)
}
