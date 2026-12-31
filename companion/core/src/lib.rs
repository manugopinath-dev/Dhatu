//! What the companion does with a sentence, without a screen, a network or a model.
//!
//! Plain code reads the question and looks it up in the library, and Dhatu reads commands. Every answer is a verse
//! with its source, so nothing here can make one up.

mod companion;
mod library;
mod parts;
mod question;
mod spelling;

pub use companion::{Companion, Reply};
pub use library::{Library, LibraryError, Meaning, Verse, Volume};
pub use parts::{Part, PartTool, Parts, Uses};
pub use question::{understand, Book, Question};
