//! Dhatu in Rust: the verb picks the tool, and the other words fill its inputs.
//!
//! It decides exactly like the TypeScript, which stays the source of truth. `test/rust.test.ts` compares the two.
//! Not here yet: `talk`, `packSkill`, and the grammar from `dhatu/epics`.

mod decide;
mod english;
mod learn;
mod reading;
mod roots;
mod sanskrit;
mod skill;
mod tables;
mod text;

pub use decide::{decide, inputs_of, read, Action, Decision};
pub use learn::{learn, Examples, LearnOptions};
pub use reading::{Reading, Role};
pub use roots::{find_root, FoundRoot};
pub use sanskrit::to_iast;
pub use skill::{unpack_skill, NotASkill, Skill, Source, Tool};
