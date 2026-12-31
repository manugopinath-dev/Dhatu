//! The calculations of a book, step by step, each step with the verse that it comes from.
//!
//! A file of calculations goes with a book. Like a part, it holds no code and may later come from a stranger: it has only
//! whole numbers, `+ - * / %` and four functions, and anything else is refused. Numbers that the book spells with words
//! stay in those words, so a reader can check them.
use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

const MAX_FILE: usize = 200_000;
const FUNCTIONS: [&str; 4] = ["sine", "arc", "abs", "sqrt"];
/// Minutes that the clock of India is ahead of the Sun in Ujjain, where the book counts from.
const UJJAIN: i64 = 27;
/// The Julian day number of the first day of the Kali age, 18 February 3102 BCE. The book doesn't tie it to our calendar, scholars do.
const KALI: i64 = 588_466;
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calculations {
    v: u32,
    /// The file of the book. Without it on the phone, there is nothing to show as a source.
    pub book: String,
    pub title: String,
    /// Sines for every 225 minutes of a quarter circle.
    sines: Vec<i128>,
    names: HashMap<String, Vec<String>>,
    shared: HashMap<String, Vec<Step>>,
    pub tools: Vec<Calculation>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calculation {
    pub name: String,
    pub does: String,
    /// Each list has the words that a sentence needs. One list is enough.
    asks: Vec<Vec<String>>,
    /// How to ask for it.
    pub ask: String,
    pub date: bool,
    /// "time" and "place", when there is no answer without them.
    #[serde(default)]
    pub needs: Vec<String>,
    /// The subjects that offer it. Without any, all do.
    #[serde(default)]
    pub only: Vec<String>,
    steps: Vec<Step>,
    answer: String,
    /// Where the method is from, if not only from the book.
    by: Option<String>,
    note: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Step {
    Shared {
        r#use: String,
    },
    /// A number in words. Sanskrit says the last digits first.
    Number {
        name: String,
        says: String,
        words: Vec<(String, String)>,
        verse: (String, i64),
    },
    Do {
        name: String,
        says: String,
        r#do: String,
        verse: Option<(String, i64)>,
        r#as: Option<String>,
    },
}

/// One line of the work.
#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub says: String,
    /// Such as "4,320,000 ÷ 10". Empty for a number that the book gives.
    pub work: String,
    pub value: String,
    pub words: Vec<(String, String)>,
    #[serde(skip)]
    pub verse: Option<(String, i64)>,
    pub citation: Option<String>,
    pub original: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Worked {
    pub answer: String,
    pub by: Option<String>,
    pub note: Option<String>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
}

/// A city of India, in minutes of a circle north of the equator and east of Greenwich.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub name: String,
    words: Vec<String>,
    north: i64,
    east: i64,
}

impl Place {
    pub fn starter() -> Vec<Self> {
        serde_json::from_str(include_str!("../../places.json")).expect("a test checks the places in the app")
    }

    pub fn is_in(&self, list: &[String]) -> bool {
        self.words.iter().any(|name| list.contains(name))
    }
}

/// When and where, for a calculation.
#[derive(Clone, Copy, Debug)]
pub struct When<'a> {
    pub date: Date,
    /// Minutes since midnight on the clock of India.
    pub time: Option<i64>,
    pub place: Option<&'a Place>,
}

impl When<'_> {
    /// Such as "19 June 1989, 5:30 am, Cuttack", which `Date::find` and `clock` read back.
    pub fn typed(&self) -> String {
        let time = self.time.map(|time| format!(", {}:{:02} {}", (time / 60 + 11) % 12 + 1, time % 60, if time < 720 { "am" } else { "pm" }));
        let place = self.place.map(|place| format!(", {}", place.name));
        format!("{}{}{}", self.date, time.unwrap_or_default(), place.unwrap_or_default())
    }

    pub fn has(&self, need: &str) -> bool {
        match need {
            "time" => self.time.is_some(),
            "place" => self.place.is_some(),
            _ => false,
        }
    }
}

static CLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(\d{1,2})(?:[:.](\d{2}))?\s*([ap])\.?\s?m\b\.?|\b(\d{1,2}):(\d{2})\b").unwrap());

/// Takes the time of day out of a sentence, so that its numbers don't look like a date. An hour past the end of the day is an error.
pub fn clock(text: &str) -> (Option<Result<i64, String>>, String) {
    let Some(found) = CLOCK.captures(text) else { return (None, text.to_string()) };
    let number = |at: usize| found.get(at).and_then(|part| part.as_str().parse::<i64>().ok());
    let (hour, minute) = (number(1).or(number(4)).unwrap_or(24), number(2).or(number(5)).unwrap_or(0));
    let half = found.get(3).map(|half| half.as_str().to_lowercase());
    let is_said = |list: &[&str]| list.iter().any(|word| text.to_lowercase().contains(word));
    let is_night = is_said(&["night", "रात", "இரவு"]);
    let hour = match half.as_deref() {
        Some(_) if !(1..=12).contains(&hour) => 24,
        Some("p") => hour % 12 + 12,
        Some(_) => hour % 12,
        None if hour == 12 && is_night => 0,
        None if hour < 12 && (is_said(&["evening", "afternoon", "शाम", "दोपहर", "மாலை"]) || (is_night && hour >= 6)) => hour + 12,
        None => hour,
    };
    let time = if hour < 24 && minute < 60 { Ok(hour * 60 + minute) } else { Err("There is no such time. Write it as 5:30 am or 17:30.".into()) };
    (Some(time), text.replace(&found[0], " "))
}

impl Date {
    /// `None` for a day that doesn't exist.
    pub fn new(year: i64, month: i64, day: i64) -> Option<Self> {
        let date = Self { year, month, day };
        ((1..=9999).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day) && Self::from_number(date.number()) == date).then_some(date)
    }

    /// The Julian day number, in the Gregorian calendar.
    fn number(self) -> i64 {
        let early = i64::from(self.month < 3);
        let (y, m) = (self.year + 4800 - early, self.month + 12 * early - 3);
        self.day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
    }

    fn from_number(number: i64) -> Self {
        let a = number + 32044;
        let b = (4 * a + 3) / 146_097;
        let c = a - 146_097 * b / 4;
        let d = (4 * c + 3) / 1461;
        let e = c - 1461 * d / 4;
        let m = (5 * e + 2) / 153;
        Self { day: e - (153 * m + 2) / 5 + 1, month: m + 3 - 12 * (m / 10), year: 100 * b + d - 4800 + m / 10 }
    }

    /// Reads "2026-12-31".
    pub fn read(text: &str) -> Option<Self> {
        let parts: Vec<i64> = text.split('-').map(|part| part.parse().ok()).collect::<Option<_>>()?;
        let [year, month, day] = parts[..] else { return None };
        Self::new(year, month, day)
    }

    /// The date in a sentence. The day stands before the month, as in India.
    pub fn find(list: &[String], numbers: &[Option<u32>], today: Self) -> Option<Result<Self, String>> {
        // A written date counts more: "my horoscope today, born on 19 June 1989".
        let written = Self::written(list, numbers);
        if written.is_some() {
            return written;
        }
        let near = [("today", 0), ("now", 0), ("आज", 0), ("இன்று", 0), ("tomorrow", 1), ("நாளை", 1), ("yesterday", -1), ("நேற்று", -1)];
        near.iter().find(|(word, _)| list.iter().any(|typed| typed == word)).map(|(_, days)| Ok(Self::from_number(today.number() + days)))
    }

    fn written(list: &[String], numbers: &[Option<u32>]) -> Option<Result<Self, String>> {
        let number = |at: Option<usize>| at.and_then(|at| numbers.get(at)).copied().flatten().map(i64::from);
        let month = |word: &String| MONTHS.iter().position(|name| word == name || *word == name[..3]).map(|at| at as i64 + 1);
        let found = list.iter().enumerate().find_map(|(i, word)| {
            let (before, after, last) = (number(i.checked_sub(1)), number(Some(i + 1)), number(Some(i + 2)));
            if let Some(month) = month(word) {
                return match (before, after, last) {
                    (Some(day), Some(year), _) | (None, Some(day), Some(year)) => Some((year, month, day)),
                    _ => None,
                };
            }
            let (first, second, third) = (number(Some(i))?, after?, last?);
            Some(if first > 31 { (first, second, third) } else { (third, second, first) })
        });
        found.map(|(year, month, day)| Self::new(year, month, day).ok_or_else(|| "There is no such date. Write it as 15 August 1947, with the full year.".into()))
    }
}
impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let month = MONTHS[self.month as usize - 1];
        write!(f, "{} {}{} {}", self.day, month[..1].to_uppercase(), &month[1..], self.year)
    }
}

impl Calculations {
    pub fn read(text: &str) -> Result<Self, String> {
        if text.len() > MAX_FILE {
            return Err("The file is too large for calculations.".into());
        }
        let all: Self = serde_json::from_str(text).map_err(|error| format!("These are not calculations: {error}"))?;
        if all.v != 1 {
            return Err("These calculations were made for another version of the app.".into());
        }
        if all.sines.len() != 25 || all.sines[0] != 0 || all.sines.windows(2).any(|pair| pair[0] >= pair[1]) || all.sines[24] > 1_000_000 {
            return Err("The table of sines must grow from 0 in 24 steps.".into());
        }
        // Running each one finds unknown names and numbers that are too large.
        for tool in &all.tools {
            let place = Place { name: "Ujjain".into(), words: Vec::new(), north: 1391, east: 4546 };
            all.work(tool, &When { date: Date { year: 2000, month: 1, day: 1 }, time: Some(720), place: Some(&place) }).map_err(|error| format!("{}: {error}", tool.name))?;
        }
        Ok(all)
    }

    /// The ones that come with the app.
    pub fn starter() -> Vec<Self> {
        vec![Self::read(include_str!("../../calculations/suryasiddhanta.json")).expect("a test checks the calculations in the app")]
    }

    /// The calculation that a sentence asks for. More words win, and then one that has all it needs. "Sunsign" is the same as "sun sign".
    pub fn find(&self, list: &[String], when: &When) -> Option<&Calculation> {
        let has = |need: &String| list.iter().any(|word| word == need || (!need.is_ascii() && word.starts_with(need.as_str())));
        let size = |tool: &Calculation| tool.asks.iter().filter(|need| !need.is_empty() && (need.iter().all(has) || list.contains(&need.concat()))).map(Vec::len).max();
        // On a tie the first one wins.
        self.tools.iter().rev().filter_map(|tool| Some((size(tool)?, tool))).max_by_key(|(size, tool)| (*size, tool.needs.iter().all(|need| when.has(need)))).map(|(_, tool)| tool)
    }

    pub fn work(&self, tool: &Calculation, when: &When) -> Result<Worked, String> {
        let date = when.date;
        let mut steps = Vec::new();
        for step in &tool.steps {
            match step {
                Step::Shared { r#use } => steps.extend(self.shared.get(r#use).ok_or_else(|| format!("There are no steps called \"{}\".", r#use))?),
                step => steps.push(step),
            }
        }
        let kali_days = date.number() - KALI;
        // Without a time it is 6 in the morning, as almanacs do.
        let minute = when.time.map_or(360, |time| time - UJJAIN);
        let time = when.time.map_or("6:00 am in Ujjain, because you gave none".into(), |time| {
            format!("{}:{:02} {} Indian time", (time / 60 + 11) % 12 + 1, time % 60, if time < 720 { "am" } else { "pm" })
        });
        let mut values = HashMap::from([("kali_days".to_string(), i128::from(kali_days)), ("minute".to_string(), minute.into())]);
        let mut shown = HashMap::from([("date".to_string(), date.to_string()), ("time".to_string(), time), ("kali_days".to_string(), grouped(kali_days.into())), ("minute".to_string(), minute.to_string())]);
        if let Some(place) = when.place {
            values.extend([("north".to_string(), place.north.into()), ("east".to_string(), place.east.into())]);
            shown.insert("city".to_string(), place.name.clone());
        }
        let mut lines = Vec::new();
        for step in steps {
            let (name, says, work, value, words, verse, kind) = match step {
                Step::Shared { .. } => return Err("Shared steps can't use others.".into()),
                Step::Number { name, says, words, verse } => {
                    let digits: String = words.iter().rev().map(|(_, digits)| digits.as_str()).collect();
                    let value = digits.parse().map_err(|_| format!("\"{digits}\" is not a number."))?;
                    (name, says, String::new(), value, words.clone(), Some(verse.clone()), None)
                }
                Step::Do { name, says, r#do, verse, r#as } => {
                    let mut sum = Sum::new(r#do, &values, &self.sines)?;
                    let value = sum.all()?;
                    (name, says, sum.shown.trim().to_string(), value, Vec::new(), verse.clone(), r#as.as_deref())
                }
            };
            let text = match kind {
                None => grouped(value),
                Some("angle") => format!("{}° {}′", value / 60, value % 60),
                Some(list) => {
                    let names = self.names.get(list).ok_or_else(|| format!("There are no names called \"{list}\"."))?;
                    usize::try_from(value).ok().and_then(|at| names.get(at)).ok_or_else(|| format!("{value} has no name in \"{list}\"."))?.clone()
                }
            };
            lines.push(Line { says: filled(says, &shown), work, value: text.clone(), words, verse, citation: None, original: None });
            values.insert(name.clone(), value);
            shown.insert(name.clone(), text);
        }
        Ok(Worked { answer: filled(&tool.answer, &shown), by: tool.by.clone(), note: tool.note.as_ref().map(|note| filled(note, &shown)), lines })
    }
}

fn filled(text: &str, values: &HashMap<String, String>) -> String {
    values.iter().fold(text.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

/// 4320000 becomes 4,320,000.
fn grouped(value: i128) -> String {
    let digits = value.unsigned_abs().to_string();
    let parts: Vec<&str> = digits.as_bytes().rchunks(3).rev().map(|part| std::str::from_utf8(part).unwrap_or_default()).collect();
    format!("{}{}", if value < 0 { "-" } else { "" }, parts.join(","))
}

/// Works out one line, and writes it down with numbers in place of names.
struct Sum<'a> {
    rest: Vec<String>,
    values: &'a HashMap<String, i128>,
    sines: &'a [i128],
    shown: String,
}

impl<'a> Sum<'a> {
    fn new(text: &str, values: &'a HashMap<String, i128>, sines: &'a [i128]) -> Result<Self, String> {
        // The length also keeps brackets from going too deep.
        if text.len() > 200 {
            return Err("A line is too long.".into());
        }
        let mut rest: Vec<String> = Vec::new();
        let mut in_word = false;
        for c in text.chars() {
            let is_word = c.is_ascii_alphanumeric() || c == '_';
            match rest.last_mut() {
                Some(last) if is_word && in_word => last.push(c),
                _ if is_word || "+-*/%()".contains(c) => rest.push(c.into()),
                _ if c == ' ' => {}
                _ => return Err(format!("\"{c}\" can't be in a calculation.")),
            }
            in_word = is_word;
        }
        rest.reverse();
        Ok(Self { rest, values, sines, shown: String::new() })
    }

    fn all(&mut self) -> Result<i128, String> {
        let value = self.sum()?;
        if self.rest.is_empty() { Ok(value) } else { Err("A line doesn't end where it should.".into()) }
    }

    fn next_in(&mut self, list: &[&str]) -> Option<String> {
        self.rest.last().filter(|next| list.contains(&next.as_str()))?;
        self.rest.pop()
    }

    fn sum(&mut self) -> Result<i128, String> {
        let mut value = self.product()?;
        while let Some(sign) = self.next_in(&["+", "-"]) {
            self.shown += if sign == "+" { " + " } else { " − " };
            let other = self.product()?;
            value = if sign == "+" { value.checked_add(other) } else { value.checked_sub(other) }.ok_or("A number is too large.")?;
        }
        Ok(value)
    }

    /// Division leaves the rest away, as the book does.
    fn product(&mut self) -> Result<i128, String> {
        let mut value = self.single()?;
        while let Some(sign) = self.next_in(&["*", "/", "%"]) {
            self.shown += match sign.as_str() { "*" => " × ", "/" => " ÷ ", _ => ", without every whole " };
            let other = self.single()?;
            let result = match sign.as_str() {
                "*" => value.checked_mul(other),
                "/" => value.checked_div(other),
                _ => value.checked_rem_euclid(other),
            };
            value = result.ok_or("A number is too large, or is divided by zero.")?;
        }
        Ok(value)
    }

    fn single(&mut self) -> Result<i128, String> {
        let next = self.rest.pop().ok_or("A line ends too early.")?;
        if next == "(" || FUNCTIONS.contains(&next.as_str()) {
            if next != "(" {
                self.shown += &next;
                self.next_in(&["("]).ok_or("A function needs brackets.")?;
            }
            self.shown.push('(');
            let value = self.sum()?;
            self.next_in(&[")"]).ok_or("A bracket stays open.")?;
            self.shown.push(')');
            return self.function(&next, value);
        }
        let value = match next.parse::<i128>() {
            Ok(value) => value,
            Err(_) => *self.values.get(&next).ok_or_else(|| format!("\"{next}\" is not known yet."))?,
        };
        self.shown += &grouped(value);
        Ok(value)
    }

    fn function(&self, name: &str, value: i128) -> Result<i128, String> {
        let table = self.sines;
        Ok(match name {
            "abs" => value.checked_abs().ok_or("A number is too large.")?,
            "sqrt" => u128::try_from(value).map_err(|_| "There is no root of a number below zero.")?.isqrt() as i128,
            // Between two sines of the table, a straight line.
            "sine" => {
                let around = value.rem_euclid(21600);
                let half = around % 10800;
                let quarter = if half > 5400 { 10800 - half } else { half };
                let at = (quarter / 225) as usize;
                let more = table.get(at + 1).map_or(0, |next| (next - table[at]) * (quarter % 225) / 225);
                if around >= 10800 { -(table[at] + more) } else { table[at] + more }
            }
            // The same table, read backwards.
            "arc" => {
                let size = value.checked_abs().ok_or("A number is too large.")?;
                let at = table.iter().rposition(|sine| *sine <= size).unwrap_or(0);
                let more = match table.get(at + 1) {
                    Some(next) => (size - table[at]) * 225 / (next - table[at]),
                    None if size == table[at] => 0,
                    None => return Err("A sine is larger than the radius.".into()),
                };
                (at as i128 * 225 + more) * value.signum()
            }
            _ => value,
        })
    }
}
