use std::collections::HashMap;

use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};

use crate::reading::Role;

/// Where an input comes from: a role in the sentence, or the time in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Source {
    Role(Role),
    Time(Time),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Time {
    Time,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Tool {
    pub name: String,
    /// The Sanskrit root of its action, such as `preṣ` for sending.
    #[serde(default)]
    pub root: Option<String>,
    /// Where each input comes from. The first source that is in the sentence is used.
    #[serde(default, deserialize_with = "one_or_more")]
    pub inputs: IndexMap<String, Vec<Source>>,
}

fn one_or_more<'de, D: Deserializer<'de>>(from: D) -> Result<IndexMap<String, Vec<Source>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Sources {
        One(Source),
        More(Vec<Source>),
    }
    let inputs = IndexMap::<String, Sources>::deserialize(from)?;
    Ok(inputs.into_iter().map(|(name, from)| (name, match from { Sources::One(source) => vec![source], Sources::More(list) => list })).collect())
}

/// Everything Dhatu needs to understand requests for some tools. It holds no code, so it is safe to load from outside.
#[derive(Clone, Debug)]
pub struct Skill {
    pub tools: Vec<Tool>,
    /// For each feature, a whole number per tool, and a last one for requests that no tool fits.
    pub weights: HashMap<String, Vec<i32>>,
    /// Below this lead per feature, Dhatu says that it isn't sure.
    pub sure_from: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotASkill;
impl std::fmt::Display for NotASkill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("This is not a Dhatu skill")
    }
}
impl std::error::Error for NotASkill {}

/// A tiny string can unpack into gigabytes.
const MAX_TEXT: usize = 2_000_000;

/// Reads a skill that `packSkill` made, for example from a QR code.
pub fn unpack_skill(packed: &str) -> Result<Skill, NotASkill> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Head {
        v: u32,
        sure_from: i64,
        tools: Vec<Tool>,
    }
    let bytes = miniz_oxide::inflate::decompress_to_vec_with_limit(&from_base45(packed)?, MAX_TEXT).map_err(|_| NotASkill)?;
    let text = String::from_utf8(bytes).map_err(|_| NotASkill)?;
    let mut lines = text.split('\n');
    let Head { v, sure_from, tools } = serde_json::from_str(lines.next().unwrap_or("")).map_err(|_| NotASkill)?;
    if v != 1 {
        return Err(NotASkill);
    }
    let features = lines.next().unwrap_or("");
    let mut rows = lines.next().unwrap_or("").split(' ');
    let mut weights = HashMap::new();
    for feature in features.split('\t').filter(|_| !features.is_empty()) {
        weights.insert(feature.to_string(), unpack_row(rows.next().unwrap_or(""), tools.len() + 1)?);
    }
    Ok(Skill { tools, weights, sure_from })
}

/// "c3f-1" is 3 for the third tool and -1 for the sixth.
fn unpack_row(text: &str, size: usize) -> Result<Vec<i32>, NotASkill> {
    let mut row = vec![0; size];
    let mut rest = text;
    while !rest.is_empty() {
        let letters = rest.find(|c: char| !c.is_ascii_lowercase()).ok_or(NotASkill)?;
        let (name, after) = rest.split_at(letters);
        let end = after.char_indices().skip(1).find(|(_, c)| c.is_ascii_lowercase()).map_or(after.len(), |(i, _)| i);
        let (value, next) = after.split_at(end);
        let index = name.bytes().try_fold(0usize, |sum, letter| sum.checked_mul(26)?.checked_add(usize::from(letter - b'a') + 1)).ok_or(NotASkill)?;
        *index.checked_sub(1).and_then(|index| row.get_mut(index)).ok_or(NotASkill)? = value.parse().map_err(|_| NotASkill)?;
        rest = next;
    }
    Ok(row)
}

/// Base45, as in RFC 9285: two bytes become three characters.
fn from_base45(text: &str) -> Result<Vec<u8>, NotASkill> {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    let digits = text.bytes().map(|byte| ALPHABET.iter().position(|&letter| letter == byte).ok_or(NotASkill)).collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::with_capacity(digits.len() / 3 * 2 + 1);
    for part in digits.chunks(3) {
        let value = part.iter().rev().fold(0, |sum, digit| sum * 45 + digit);
        match part.len() {
            3 => out.extend(u16::try_from(value).map_err(|_| NotASkill)?.to_be_bytes()),
            2 => out.push(u8::try_from(value).map_err(|_| NotASkill)?),
            _ => return Err(NotASkill),
        }
    }
    Ok(out)
}
