//! What the books are about, so that "do you know astrology" opens the right ones.
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub title: String,
    /// What people call it. Each name is a list of words.
    words: Vec<Vec<String>>,
    /// Files without their ending. "ramayana" is also every "ramayana-ba".
    books: Vec<String>,
    pub note: Option<String>,
}

impl Subject {
    pub fn starter() -> Vec<Self> {
        serde_json::from_str(include_str!("../../subjects.json")).expect("a test checks the subjects in the app")
    }

    pub fn has(&self, file: &str) -> bool {
        let stem = file.trim_end_matches(".dhatu");
        self.books.iter().any(|book| stem == book || stem.strip_prefix(book.as_str()).is_some_and(|rest| rest.starts_with('-')))
    }

    /// The words without the name of the subject, if it is in there. A longer name wins.
    pub fn without(&self, list: &[String]) -> Option<Vec<String>> {
        let name = self.words.iter().filter_map(|name| Some((list.windows(name.len().max(1)).position(|part| part == name)?, name.len()))).max_by_key(|(_, size)| *size);
        name.map(|(at, size)| [&list[..at], &list[at + size..]].concat())
    }
}
