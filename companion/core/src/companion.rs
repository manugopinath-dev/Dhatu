use dhatu::{decide, Action, Decision, Skill};
use serde::Serialize;

use crate::library::{Library, LibraryError, Meaning, Verse};
use crate::question::{understand, Question};

const VERSES: usize = 3;

/// What the app shows for a sentence.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Reply {
    /// Verses that answer the question, first the best one.
    Verses { verses: Vec<Verse> },
    Meaning { meanings: Vec<Meaning> },
    /// Something for the board to do.
    Command { decision: Decision },
    /// The library has nothing on it.
    Nothing,
    /// It is a question for the library, and there is none on this phone yet.
    NoLibrary,
}

/// Holds one conversation.
pub struct Companion {
    pub library: Library,
    /// What the board can do.
    pub skill: Option<Skill>,
    /// The verse that "the next one" starts from.
    last: Option<Verse>,
}

impl Companion {
    pub fn new(library: Library, skill: Option<Skill>) -> Self {
        Self { library, skill, last: None }
    }

    pub fn say(&mut self, text: &str) -> Result<Reply, LibraryError> {
        let (question, is_for_library) = understand(text);
        if !is_for_library {
            // Only a sure command counts. The board should never act on a guess.
            if let Some(decision) = self.skill.as_ref().map(|skill| decide(skill, text)).filter(|decision| matches!(decision.action, Action::Call | Action::Stop)) {
                return Ok(Reply::Command { decision });
            }
        }
        let library = &self.library;
        if library.is_empty() {
            return Ok(Reply::NoLibrary);
        }
        let verses = match question {
            Question::Numbered { book, numbers } => library.verse(book, &numbers)?.into_iter().collect(),
            Question::Step { forward } => self.last.as_ref().map(|last| library.step(last, forward)).transpose()?.flatten().into_iter().collect(),
            Question::Meaning { word } => {
                let meanings = library.meaning(&word)?;
                if !meanings.is_empty() {
                    return Ok(Reply::Meaning { meanings });
                }
                library.about(None, &[word], VERSES)?
            }
            Question::About { book, topic } => library.about(book, &topic, VERSES)?,
        };
        let Some(first) = verses.first() else { return Ok(Reply::Nothing) };
        self.last = Some(first.clone());
        Ok(Reply::Verses { verses })
    }
}
