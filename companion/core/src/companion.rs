use dhatu::{decide, Action, Decision};
use serde::Serialize;

use crate::library::{Library, LibraryError, Meaning, Verse};
use crate::parts::{Parts, Uses};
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
    Command { decision: Decision, does: String, uses: Option<Uses> },
    /// The library has nothing on it.
    Nothing,
    /// It is a question for the library, and there is none on this phone yet.
    NoLibrary,
}

/// Holds one conversation.
pub struct Companion {
    pub library: Library,
    /// What the board can do.
    pub parts: Option<Parts>,
    /// The verse that "the next one" starts from.
    last: Option<Verse>,
}

impl Companion {
    pub fn new(library: Library, parts: Option<Parts>) -> Self {
        Self { library, parts, last: None }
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
