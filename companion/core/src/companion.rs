use dhatu::{decide, Action, Decision};
use serde::Serialize;

use crate::calculate::{clock, Calculation, Calculations, Date, When, Worked};
use crate::library::{Library, LibraryError, Meaning, Verse};
use crate::parts::{Parts, Uses};
use crate::place::{Places, Towns};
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
/// What people ask next about the same birth.
const ABOUT_A_BIRTH: [&str; 7] = ["chart_with_houses", "chart", "rising", "moon_sign", "nakshatra", "sun_sign", "dasha"];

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
    Calculation { title: String, worked: Worked, more: Vec<Ask>, form: Option<Form> },
    /// The question can't be worked out as it is. With a form, people can choose what is missing.
    Problem { message: String, form: Option<Form> },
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

/// What people can choose instead of typing. The next question is `does`, a colon and what they chose, as in
/// "Birth chart: 19 June 1989, 5:30 am, Cuttack".
#[derive(Debug, Serialize)]
pub struct Form {
    pub does: String,
    /// Year, month and day, if the question had them.
    pub date: Option<[i64; 3]>,
    /// Minutes since midnight.
    pub time: Option<i64>,
    /// The state and the town, as in the lists.
    pub place: Option<[String; 2]>,
    /// "time" and "place", when there is no answer without them.
    pub needs: Vec<String>,
    /// "time" and "place", when they make the answer better.
    pub takes: Vec<String>,
    /// The states to choose from. `Companion::towns` has the towns of one.
    pub states: Vec<String>,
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
    places: Places,
    subjects: Vec<Subject>,
    /// What the conversation is about: a place in `subjects`.
    open: Option<usize>,
}

impl Companion {
    pub fn new(library: Library, parts: Option<Parts>) -> Self {
        Self { library, parts, last: None, today: None, calculations: Calculations::starter(), places: Places::starter(), subjects: Subject::starter(), open: None }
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

    pub fn towns(&self, state: &str) -> Towns {
        self.places.towns(state)
    }

    pub fn districts(&self, state: &str) -> Vec<String> {
        self.places.districts(state)
    }

    pub fn villages(&self, state: &str, district: &str) -> Vec<String> {
        self.places.villages_of(state, district)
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
        // The name of a town can have any word in it, so it doesn't count for the rest.
        let (place, list) = self.places.find(&words(&text));
        let list = &list[..];
        // Kurali is a town, and not the Kural.
        let question = if place.is_some() { &understand(&list.join(" ")).0 } else { question };
        let numbers: Vec<_> = list.iter().map(|word| number_of(word)).collect();
        let today = self.today.unwrap_or(Date { year: 2000, month: 1, day: 1 });
        let date = Date::find(list, &numbers, today);
        let mut when = When { date: today, time: time.as_ref().and_then(|time| time.as_ref().ok()).copied(), place: place.as_ref() };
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
        let known = date.as_ref().and_then(|date| date.as_ref().ok()).copied();
        if let Some(Err(message)) = time {
            return Ok(Some(Reply::Problem { message, form: Some(self.form(tool, known, &when)) }));
        }
        let is_birthday = |date: &Date| self.today.is_none_or(|today| (date.year, date.month, date.day) < (today.year, today.month, today.day));
        when.date = match date {
            Some(Err(message)) => return Ok(Some(Reply::Problem { message, form: Some(self.form(tool, None, &when)) })),
            Some(Ok(date)) if !(is_own_chart && tool.only.iter().any(|only| only == ASTROLOGY)) || is_birthday(&date) => date,
            // "My sun sign" is about a birthday, never about today. "My horoscope today" needs the birthday too.
            found if tool.date && (found.is_some() || is_own_chart || list.iter().any(|word| OWN.contains(&word.as_str()))) => {
                return Ok(Some(Reply::Problem { message: "When were you born?".into(), form: Some(self.form(tool, None, &when)) }));
            }
            _ if tool.date && self.today.is_none() => return Ok(Some(Reply::Problem { message: "For which date?".into(), form: Some(self.form(tool, None, &when)) })),
            _ => today,
        };
        if tool.needs.iter().any(|need| !when.has(need)) {
            let needs = tool.needs.join(" and the ");
            let date = (tool.only.iter().all(|only| only != ASTROLOGY) || known.is_some()).then_some(when.date);
            return Ok(Some(Reply::Problem { message: format!("This needs the {needs}. I know the towns and villages of India."), form: Some(self.form(tool, date, &when)) }));
        }
        let mut worked = match all.work(tool, &when) {
            Ok(worked) => worked,
            Err(message) => return Ok(Some(Reply::Problem { message, form: None })),
        };
        for line in &mut worked.lines {
            let verse = line.verse.as_ref().map(|(chapter, n)| self.library.cited(&all.book, chapter, *n)).transpose()?.flatten();
            (line.citation, line.original) = verse.map(|verse| (verse.citation, verse.original)).unzip();
        }
        // Only a day before today can be a birthday.
        let is_birth = known.is_some_and(|date| is_birthday(&date)) && ABOUT_A_BIRTH.contains(&tool.name.as_str());
        let is_chart = |name: &str| name.starts_with("chart");
        let next = |one: &&Calculation| one.name != tool.name && !(is_chart(&one.name) && is_chart(&tool.name)) && one.needs.iter().all(|need| when.has(need));
        let mut more: Vec<&Calculation> = ABOUT_A_BIRTH.iter().filter(|_| is_birth).filter_map(|name| all.tools.iter().find(|one| one.name == *name)).filter(next).collect();
        // One chart is enough, and the first one has the houses.
        let mut charts = 0;
        more.retain(|one| !is_chart(&one.name) || { charts += 1; charts == 1 });
        let more = more.iter().map(|one| Ask { does: one.does.clone(), ask: format!("{}: {}", one.does, when.typed()) }).collect();
        let form = Some(self.form(tool, Some(when.date), &when)).filter(|form| is_birth && form.takes.iter().any(|need| !when.has(need)));
        Ok(Some(Reply::Calculation { title: all.title.clone(), worked, more, form }))
    }

    fn form(&self, tool: &Calculation, date: Option<Date>, when: &When) -> Form {
        let takes = if tool.only.iter().any(|only| only == ASTROLOGY) { vec!["time".into(), "place".into()] } else { tool.needs.clone() };
        let states = if takes.iter().any(|take| take == "place") { self.places.states() } else { Vec::new() };
        Form {
            does: tool.does.clone(),
            date: date.map(|date| [date.year, date.month, date.day]),
            time: when.time,
            place: when.place.map(|place| [place.state.clone(), place.label.clone()]),
            needs: tool.needs.clone(),
            takes,
            states,
        }
    }
}

fn is_filler(word: &str) -> bool {
    is_empty(word) || OPEN.contains(&word)
}
