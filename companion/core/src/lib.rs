//! What the companion does with a sentence, without a screen, a network or a model.
//!
//! Plain code reads the question and looks it up in the library, and Dhatu reads commands. Every answer is a verse
//! with its source, so nothing here can make one up.

mod calculate;
mod companion;
mod library;
mod parts;
mod place;
mod question;
mod spelling;
mod subject;
pub mod updates;

pub use calculate::{clock, Calculations, Date, Line, When, Worked};
pub use companion::{Ask, Companion, OpenBook, Reply};
pub use library::{Library, LibraryError, Meaning, Verse, Volume};
pub use place::{Place, Places, Towns, CREDIT};
pub use parts::{Part, PartTool, Parts, Uses};
pub use question::{understand, Book, Question};
pub use subject::Subject;
