//! The parts a board can have, such as a camera, and what Dhatu can do with each one.
//!
//! A part is a small file that describes tools. It holds no code, and may later come from a stranger, so anything that
//! this file doesn't know is refused.
use std::collections::{HashMap, HashSet};

use dhatu::{learn, Examples, LearnOptions, Skill, Source, Tool};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// What the firmware can drive. A part with another driver needs new firmware first.
const DRIVERS: [&str; 6] = ["ov-camera", "i2s-speaker", "i2s-microphone", "ws2812", "esp-now", "switch"];
const MAX_FILE: usize = 32_000;

/// What the app has to ask for before a tool may use it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Uses {
    Camera,
    Microphone,
    /// A motor, a lock, a valve or anything else that moves.
    Movement,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Part {
    v: u32,
    pub part: String,
    pub title: String,
    pub driver: String,
    pub needs_psram: bool,
    /// How to connect it.
    pub guide: String,
    pub tools: Vec<PartTool>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartTool {
    pub name: String,
    pub does: String,
    pub uses: Option<Uses>,
    inputs: IndexMap<String, Sources>,
    examples: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Sources {
    One(Source),
    More(Vec<Source>),
}

impl Part {
    pub fn read(text: &str) -> Result<Self, String> {
        if text.len() > MAX_FILE {
            return Err("The file is too large for a part.".into());
        }
        let part: Part = serde_json::from_str(text).map_err(|error| format!("This is not a part: {error}"))?;
        if part.v != 1 {
            return Err("This part was made for another version of the app.".into());
        }
        if !DRIVERS.contains(&part.driver.as_str()) {
            return Err(format!("The firmware can't drive \"{}\" yet.", part.driver));
        }
        let is_part = is_name(&part.part) && is_text(&part.title, 80) && is_text(&part.guide, 400) && (1..=12).contains(&part.tools.len());
        let is_tool = |tool: &PartTool| {
            is_name(&tool.name)
                && is_text(&tool.does, 120)
                && tool.inputs.len() <= 6
                && tool.inputs.keys().all(|name| is_name(name))
                && (4..=40).contains(&tool.examples.len())
                && tool.examples.iter().all(|example| is_text(example, 120))
        };
        if is_part && part.tools.iter().all(is_tool) { Ok(part) } else { Err("A name, a text or a list in this part is missing, too long or has hidden characters.".into()) }
    }
}

fn is_name(name: &str) -> bool {
    (1..=40).contains(&name.len()) && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// Hidden characters can make a text read differently to a person than to a computer. The two joiners stay, because
/// Hindi and Tamil need them.
fn is_text(text: &str, max: usize) -> bool {
    let is_hidden = |c: char| c.is_control() || matches!(c, '\u{ad}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}');
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(is_hidden)
}

/// The parts of one board, and the skill that Dhatu learned for them.
#[derive(Debug)]
pub struct Parts {
    pub parts: Vec<Part>,
    pub skill: Skill,
}

impl Parts {
    /// `other` are sentences that no part should act on.
    pub fn new(parts: Vec<Part>, other: Vec<String>) -> Result<Self, String> {
        let mut names = HashSet::new();
        if let Some(twice) = parts.iter().flat_map(|part| &part.tools).find(|tool| !names.insert(&tool.name)) {
            return Err(format!("Two tools have the name \"{}\".", twice.name));
        }
        let mut tools = Vec::new();
        let mut examples = Examples { tools: HashMap::new(), other };
        for tool in parts.iter().flat_map(|part| &part.tools) {
            let inputs = tool.inputs.iter().map(|(name, from)| (name.clone(), match from { Sources::One(source) => vec![*source], Sources::More(list) => list.clone() })).collect();
            tools.push(Tool { name: tool.name.clone(), root: None, inputs });
            examples.tools.insert(tool.name.clone(), tool.examples.clone());
        }
        let skill = learn(tools, &examples, LearnOptions::default());
        Ok(Self { parts, skill })
    }

    /// The parts that come with the app.
    pub fn starter() -> Self {
        let parts = STARTER.iter().map(|text| Part::read(text)).collect::<Result<_, _>>();
        let other = serde_json::from_str(include_str!("../../parts/other.json"));
        parts.and_then(|parts| Self::new(parts, other.map_err(|error| error.to_string())?)).expect("a test checks the parts in the app")
    }

    pub fn tool(&self, name: &str) -> Option<&PartTool> {
        self.parts.iter().flat_map(|part| &part.tools).find(|tool| tool.name == name)
    }
}

const STARTER: [&str; 6] = [
    include_str!("../../parts/camera.json"),
    include_str!("../../parts/speaker.json"),
    include_str!("../../parts/microphone.json"),
    include_str!("../../parts/led-strip.json"),
    include_str!("../../parts/other-board.json"),
    include_str!("../../parts/switch.json"),
];
