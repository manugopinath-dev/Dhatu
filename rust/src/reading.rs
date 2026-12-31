use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// The six roles (kāraka) that a word can have around a verb in Pāṇini's grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Who does it.
    Karta,
    /// What it is done to.
    Karma,
    /// With what.
    Karana,
    /// For whom, to whom.
    Sampradana,
    /// From where.
    Apadana,
    /// Where, in or on what.
    Adhikarana,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    /// The Sanskrit root of the action, or `None` if there is no verb that Dhatu knows.
    pub root: Option<String>,
    /// The verb as it was written.
    pub verb: Option<String>,
    pub roles: IndexMap<Role, String>,
    /// When it should happen.
    pub time: Option<String>,
    /// True for "don't send it".
    pub is_negated: bool,
}
