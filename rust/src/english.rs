use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use crate::reading::{Reading, Role};
use crate::roots::{find_root, FoundRoot};

/// Politeness, which carries no meaning for a tool. Longer ones come first.
const NOISE: &str = r"^(?:(?:don't forget to|do not forget to|hey|hi|hello|ok|okay|please|kindly|just|now|then|also|so|well|and|google|alexa|siri|olly|can you|could you|would you|will you|can i|could i|may i|i want you to|i would like you to|i'd like you to|i want to|i would like to|i'd like to|i need you to|i need to|you should(?! not\b)|you must(?! not\b)|help me|let's|let us|go ahead and|make sure to|make sure that you|make sure you)(?:\s+|,\s*|$))+";

const NUMBER: &str = r"(?:\d{1,2}(?:[:.]\d{2})?|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|(?:twenty|thirty|forty|fifty)(?: (?:one|two|three|four|five|six|seven|eight|nine))?|sixty|half|an?)";
const DAY: &str = r"(?:monday|tuesday|wednesday|thursday|friday|saturday|sunday)s?(?! meeting)";
const MONTH: &str = r"(?:january|february|march|april|may|june|july|august|september|october|november|december|jan|feb|mar|apr|jun|jul|aug|sept?|oct|nov|dec)";
const ORDINAL: &str = r"(?:\d{1,2}(?:st|nd|rd|th)?|first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|(?:twenty|thirty)[ -]?(?:first|second|third|fourth|fifth|sixth|seventh|eighth|ninth)|twentieth|thirtieth)";
const PART: &str = r"(?:morning|afternoon|evening|night|noon|midnight|sunrise|sunset)";
const UNIT: &str = r"(?:seconds?|minutes?|hours?|days?|weeks?|months?|years?)";

/// `\b`, `\w` and `\d` mean ASCII in JavaScript, and every alphabet in Rust.
fn regex(source: &str) -> Regex {
    let source = source
        .replace(r"\b", r"(?:(?<=[0-9A-Za-z_])(?![0-9A-Za-z_])|(?<![0-9A-Za-z_])(?=[0-9A-Za-z_]))")
        .replace(r"\w", "[0-9A-Za-z_]")
        .replace(r"\d", "[0-9]");
    Regex::new(&format!("(?i){source}")).expect("a pattern that the tests cover")
}

static NOISE_START: LazyLock<Regex> = LazyLock::new(|| regex(NOISE));
static WHEN: LazyLock<Regex> = LazyLock::new(|| {
    let period = format!("(?:day|week|weekend|weekday|month|year|hour|{DAY}|{PART})");
    let time = [
        format!(r"{NUMBER}(?: {NUMBER})? ?(?:a\. ?m\.?|p\. ?m\.?|am|pm|o'?clock)"),
        format!("(?:half past|quarter past|quarter to) {NUMBER}"),
        format!("(?:in )?{NUMBER} (?:and a half )?{UNIT}(?: from now| later)?"),
        format!("(?:the )?(?:rest|end|beginning|start) of (?:the |this |next )?{period}"),
        format!("(?:every|each|this|(?:the )?next|coming|(?:the )?following|the whole|all) (?:{NUMBER} )?{period}s?"),
        "(?:the )?day after tomorrow".into(),
        format!("(?:tomorrow|today|tonight|{DAY})(?: {PART})?"),
        format!(r"(?:the )?{ORDINAL} (?:of )?{MONTH}(?: (?:\d{{4}}|two thousand(?: and)? \w+))?"),
        format!("{MONTH} (?:the )?(?:{ORDINAL}|{NUMBER})"),
        format!("{NUMBER} {MONTH}"),
        format!("(?:in )?the {PART}"),
        "(?:(?:twelve |12 )?(?:noon|midnight)|right now|daily|weekly)".into(),
        r"\d{1,2}:\d{2}".into(),
    ]
    .join("|");
    // "at ten" and "on the seventh" are times only after these words, and only when nothing follows that they count.
    let bare = format!(r"(?:(?:at|by|until|for) {NUMBER}(?: {NUMBER})?|on the {ORDINAL})(?=$|[.,!?]| (?:and|on|in|at|from|to|for|with|please|tomorrow|today|tonight|every|this|next)\b)");
    regex(&format!(r"\b(?:(?:(?:at|on|by|for|from|in|until|before|after) )?(?:{time})(?:'s)?|{bare})(?!\w)"))
});
static LEADING: LazyLock<Regex> = LazyLock::new(|| regex("^(?:at|on|by|for|from|in) "));
static TRAILING: LazyLock<Regex> = LazyLock::new(|| regex(r"\s+(?:please|thanks|thank you|now|google|alexa|siri|olly)[^0-9A-Za-z_]*$"));
/// A no at the start of a sentence whose verb we don't know.
static OPENS_WITH_NO: LazyLock<Regex> =
    LazyLock::new(|| regex(r"^(?:(?:please|no|ok|okay|hey|and|but|you|we|let's) )*(?:don't|dont|do not|not|never|must not|should not|shouldn't|avoid|no need to) (?!forget\b|mind\b)"));
static NEGATIONS: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\b(?:don't|dont|do not|never|no need to|not to|stop|won't|shouldn't|must not|should not)\s+(?:\w+ing\b|(?:ever |yet )?)"));
/// "Never forget to send it" and "why don't you send it" ask for the opposite.
static REMINDERS: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\b(?:don't|dont|do not|must not|should not|never) forget\b|\bwhy (?:don't|dont) (?:you|we)\b|\bwon't you\b"));

const DETERMINERS: [&str; 13] = ["a", "an", "the", "my", "your", "our", "his", "her", "their", "this", "that", "some", "another"];
const PRONOUNS: [&str; 5] = ["me", "us", "him", "them", "you"];
const NOT_WHO: [&str; 13] = ["please", "don't", "dont", "do", "not", "never", "to", "will", "should", "must", "has", "have", "did"];
const PARTICLES: [&str; 4] = ["on", "off", "up", "down"];

fn is_determiner(word: &str) -> bool {
    DETERMINERS.contains(&word) || word == "two" || word == "three"
}

fn marker(word: &str) -> Option<Role> {
    Some(match word {
        "to" | "for" => Role::Sampradana,
        "from" => Role::Apadana,
        "with" | "using" | "via" | "by" | "through" => Role::Karana,
        "in" | "on" | "at" | "into" | "inside" | "under" | "onto" | "near" => Role::Adhikarana,
        "about" | "regarding" => Role::Karma,
        _ => return None,
    })
}

/// These say no only right before the verb. "I can't sleep, play music" still wants music, and "why not play it" is a yes.
fn ends_with_no(before: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let free = |text: &str| !text.chars().last().is_some_and(is_word);
    let Some(before) = before.strip_suffix(' ') else { return false };
    ["not", "can't", "cannot", "avoid"].iter().any(|no| {
        before.strip_suffix(no).is_some_and(|start| free(start) && !start.strip_suffix("why ").is_some_and(free))
    })
}

fn tidy(text: &str) -> String {
    text.trim_matches(|c: char| c.is_whitespace() || ",.;:!?".contains(c)).split_whitespace().collect::<Vec<_>>().join(" ")
}

const CLOCK: &str = "⏱";

fn tokens_of(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    for part in text.split(|c: char| c.is_whitespace() || ",;!?".contains(c)).filter(|part| !part.is_empty()) {
        match part.strip_prefix(CLOCK) {
            Some(rest) => {
                tokens.push(CLOCK.to_string());
                if !rest.is_empty() {
                    tokens.push(rest.to_string());
                }
            }
            None => tokens.push(part.to_string()),
        }
    }
    tokens
}

/// Reads one English request: the verb first, and then what each part of the sentence does for it.
pub fn read_english(text: &str) -> Reading {
    let mut times: Vec<String> = Vec::new();
    let text = text.replace('’', "'");
    let rest = WHEN.replace_all(&text, |found: &Captures| {
        times.push(LEADING.replace(&tidy(&found[0]), "").into_owned());
        format!(" {CLOCK} ")
    });
    let rest = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    let rest = NOISE_START.replace(&rest, "").into_owned();
    let rest = TRAILING.replace(&rest, "").into_owned();
    let mut tokens = tokens_of(&rest);
    let mut lower: Vec<String> = tokens.iter().map(|token| token.to_lowercase().trim_end_matches('.').to_string()).collect();

    let mut at = 0;
    let mut found: Option<FoundRoot> = None;
    while at < tokens.len() {
        // "the order" is a thing and "order it" is an action.
        let is_thing = at > 0 && is_determiner(&lower[at - 1]);
        let next = lower.get(at + 1).map(String::as_str);
        // In "do not send it" and "make sure you send it", the first word is not the verb.
        let is_helper = matches!((lower[at].as_str(), next), ("do", Some("not")) | ("make", Some("sure")));
        if !is_thing && !is_helper {
            // "turn the light off": the second half of the verb can come later.
            let later = (at + 2..lower.len().min(at + 7)).find(|&i| PARTICLES.contains(&lower[i].as_str()) && ends_phrase(&lower, i));
            let split = later.and_then(|later| find_root(&lower[at], Some(&lower[later])));
            if let (Some(later), Some(FoundRoot { root, length: 2 })) = (later, split) {
                tokens.remove(later);
                lower.remove(later);
                found = Some(FoundRoot { root, length: 1 });
            } else {
                found = find_root(&lower[at], next);
            }
            if found.is_some() {
                break;
            }
        }
        at += 1;
    }
    let mut reading = Reading { time: Some(times.join(" ")).filter(|time| !time.is_empty()), ..Reading::default() };
    // "Weather in Delhi" has no verb, but Delhi is still the place.
    let Some(found) = found else {
        // "Don't feed the cat" is a no, also when nobody told Dhatu what feeding is.
        reading.is_negated = OPENS_WITH_NO.is_match(&lower.join(" ")).unwrap_or(false);
        fill_roles(&mut reading, &tokens, &lower, 0);
        return reading;
    };

    let mut end = at + found.length;
    let before = lower[..at].join(" ");
    reading.root = Some(found.root.to_string());
    reading.verb = Some(lower[at..end.min(lower.len())].join(" "));
    let before = format!("{} ", REMINDERS.replace_all(&before, ""));
    reading.is_negated = NEGATIONS.is_match(&format!("{before}x")).unwrap_or(false) || ends_with_no(&before);

    let subject = lower[..at].iter().filter(|word| *word != CLOCK && !NOT_WHO.contains(&word.as_str())).count();
    if subject > 0 && !reading.is_negated {
        set(&mut reading, Role::Karta, &tokens[at - subject..at]);
    }

    // "Send Priya the report" and "send me the report": the receiver stands before the thing.
    if let (Some(first), Some(second)) = (tokens.get(end), lower.get(end + 1).filter(|word| !word.is_empty())) {
        let is_pronoun = PRONOUNS.contains(&lower[end].as_str());
        if (is_pronoun || first.chars().next().is_some_and(char::is_uppercase)) && (is_determiner(second) || is_pronoun) && marker(second).is_none() {
            set(&mut reading, Role::Sampradana, &tokens[end..=end]);
            end += 1;
        }
    }

    fill_roles(&mut reading, &tokens, &lower, end);
    reading
}

/// Each small word such as "to" or "from" gives a role to the words after it. What comes first is the thing itself.
fn fill_roles(reading: &mut Reading, tokens: &[String], lower: &[String], from: usize) {
    let mut role = Role::Karma;
    let mut part: Vec<String> = Vec::new();
    for i in from..tokens.len() {
        match marker(&lower[i]) {
            Some(next) if i != tokens.len() - 1 => {
                set(reading, role, &part);
                role = next;
                part.clear();
            }
            _ if tokens[i] != CLOCK => part.push(tokens[i].clone()),
            _ => {}
        }
    }
    set(reading, role, &part);
}

fn ends_phrase(lower: &[String], i: usize) -> bool {
    lower.get(i + 1).is_none_or(|next| next == CLOCK || marker(next).is_some())
}

/// Keeps the first phrase with a role, because a second one mostly describes the first. "Me" gives way to anything.
fn set(reading: &mut Reading, role: Role, tokens: &[String]) {
    let text = tidy(&tokens.join(" "));
    let is_free = reading.roles.get(&role).is_none_or(|now| now.eq_ignore_ascii_case("me") || now.eq_ignore_ascii_case("us"));
    if !text.is_empty() && is_free {
        reading.roles.insert(role, text);
    }
}
