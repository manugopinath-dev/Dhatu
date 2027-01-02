use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde::Serialize;

use crate::english::read_english;
use crate::learn::rank;
use crate::reading::Reading;
use crate::sanskrit::read_sanskrit;
use crate::skill::{Skill, Source, Tool};
use crate::text::{clean, features};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Use the tool with the inputs.
    Call,
    /// No tool fits this request.
    None,
    /// The person said not to do it.
    Stop,
    /// Not sure. Ask the person or an LLM.
    Ask,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub action: Action,
    /// The name of the tool. With `Action::Ask` it is the best guess.
    pub tool: Option<String>,
    pub inputs: IndexMap<String, String>,
    /// Inputs of the tool that the sentence doesn't give.
    pub missing: Vec<String>,
    pub reading: Reading,
}

static DEVANAGARI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Script=Devanagari}").unwrap());

/// Reads what a sentence asks for, in English or Sanskrit.
pub fn read(text: &str) -> Reading {
    let text = clean(text);
    sanskrit_of(&text).unwrap_or_else(|| read_english(&text))
}

/// "Send Priyā the report" has a Sanskrit letter, but an English verb.
fn sanskrit_of(text: &str) -> Option<Reading> {
    if !DEVANAGARI.is_match(text) && read_english(text).root.is_some() {
        return None;
    }
    // A Sanskrit reading counts only when it has a verb. "Send the report to आशा" has an English verb.
    read_sanskrit(text).filter(|reading| reading.root.is_some())
}

/// Decides which tool a request needs, without a network or an LLM.
pub fn decide(skill: &Skill, text: &str) -> Decision {
    let text = clean(text);
    let sanskrit = sanskrit_of(&text);
    let is_sanskrit = sanskrit.is_some();
    let reading = sanskrit.unwrap_or_else(|| read_english(&text));
    let by_root: Vec<usize> = match &reading.root {
        Some(_) => (0..skill.tools.len()).filter(|&i| skill.tools[i].root == reading.root).collect(),
        None => Vec::new(),
    };
    let when_sure = if reading.is_negated { Action::Stop } else { Action::Call };

    // The examples are in another language than a Sanskrit sentence, but its root is the same in every language.
    if is_sanskrit || skill.weights.is_empty() {
        return match by_root[..] {
            [] => result(Action::None, None, reading),
            [only] => result(when_sure, Some(&skill.tools[only]), reading),
            [first, ..] => result(Action::Ask, Some(&skill.tools[first]), reading),
        };
    }

    let (label, lead) = rank(|feature| skill.weights.get(feature), &features(&text), skill.tools.len() + 1);
    // When the verb points to the same tool as the examples do, half the lead is enough.
    let needed = if by_root == [label] { skill.sure_from >> 1 } else { skill.sure_from };
    let tool = skill.tools.get(label);
    let action = if lead < needed { Action::Ask } else if tool.is_none() { Action::None } else { when_sure };
    result(action, tool, reading)
}

fn result(action: Action, tool: Option<&Tool>, reading: Reading) -> Decision {
    let inputs = tool.map(|tool| inputs_of(tool, &reading)).unwrap_or_default();
    let missing = tool.iter().flat_map(|tool| tool.inputs.keys()).filter(|name| !inputs.contains_key(*name)).cloned().collect();
    Decision { action, tool: tool.map(|tool| tool.name.clone()), inputs, missing, reading }
}

/// The inputs of a tool that a sentence gives.
pub fn inputs_of(tool: &Tool, reading: &Reading) -> IndexMap<String, String> {
    let value = |source: &Source| match source {
        Source::Role(role) => reading.roles.get(role).cloned(),
        Source::Time(_) => reading.time.clone(),
    };
    tool.inputs.iter().filter_map(|(name, from)| Some((name.clone(), from.iter().find_map(value)?))).collect()
}
