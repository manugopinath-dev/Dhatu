use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::reading::{Reading, Role};

const VOWELS: &[(char, &str)] = &[('\u{905}', "a"), ('\u{906}', "ā"), ('\u{907}', "i"), ('\u{908}', "ī"), ('\u{909}', "u"), ('\u{90a}', "ū"), ('\u{90b}', "ṛ"), ('\u{960}', "ṝ"), ('\u{90f}', "e"), ('\u{910}', "ai"), ('\u{913}', "o"), ('\u{914}', "au")];
const SIGNS: &[(char, &str)] = &[('\u{93e}', "ā"), ('\u{93f}', "i"), ('\u{940}', "ī"), ('\u{941}', "u"), ('\u{942}', "ū"), ('\u{943}', "ṛ"), ('\u{944}', "ṝ"), ('\u{947}', "e"), ('\u{948}', "ai"), ('\u{94b}', "o"), ('\u{94c}', "au"), ('\u{94d}', "")];
const CONSONANTS: &[(char, &str)] = &[('\u{915}', "k"), ('\u{916}', "kh"), ('\u{917}', "g"), ('\u{918}', "gh"), ('\u{919}', "ṅ"), ('\u{91a}', "c"), ('\u{91b}', "ch"), ('\u{91c}', "j"), ('\u{91d}', "jh"), ('\u{91e}', "ñ"), ('\u{91f}', "ṭ"), ('\u{920}', "ṭh"), ('\u{921}', "ḍ"), ('\u{922}', "ḍh"), ('\u{923}', "ṇ"), ('\u{924}', "t"), ('\u{925}', "th"), ('\u{926}', "d"), ('\u{927}', "dh"), ('\u{928}', "n"), ('\u{92a}', "p"), ('\u{92b}', "ph"), ('\u{92c}', "b"), ('\u{92d}', "bh"), ('\u{92e}', "m"), ('\u{92f}', "y"), ('\u{930}', "r"), ('\u{932}', "l"), ('\u{935}', "v"), ('\u{936}', "ś"), ('\u{937}', "ṣ"), ('\u{938}', "s"), ('\u{939}', "h"), ('\u{933}', "ḷ")];
const OTHERS: &[(char, &str)] = &[('\u{902}', "ṃ"), ('\u{903}', "ḥ"), ('\u{901}', "m̐"), ('\u{93d}', "'"), ('\u{964}', ".")];
const VERBS: &[(&str, &str)] = &[
    ("preṣ", "preṣaya preṣayatu preṣayati"),
    ("sthāpay", "sthāpaya sthāpayatu sthāpayati"),
    ("kṛ", "kuru karotu karoti racaya racayatu racayati"),
    ("yuj", "yojaya yojayatu yojayati"),
    ("lup", "lopaya lopayatu lopayati"),
    ("anviṣ", "anviṣya anviṣyatu anviṣyati"),
    ("dṛś", "paśya paśyatu paśyati darśaya darśayatu darśayati"),
    ("kath", "kathaya kathayatu kathayati vada vadatu vadati"),
    ("prach", "pṛccha pṛcchatu pṛcchati"),
    ("paṭh", "paṭha paṭhatu paṭhati"),
    ("likh", "likha likhatu likhati"),
    ("smṛ", "smara smaratu smarati smāraya smārayatu smārayati"),
    ("vāday", "vādaya vādayatu vādayati"),
    ("jāgṛ", "jāgaraya jāgarayatu jāgarayati"),
    ("udghāṭ", "udghāṭaya udghāṭayatu udghāṭayati"),
    ("pidhā", "pidhehi pidadhātu pidadhāti"),
    ("prajval", "prajvālaya prajvālayatu prajvālayati"),
    ("nirvāp", "nirvāpaya nirvāpayatu nirvāpayati"),
    ("krī", "krīṇīhi krīṇātu krīṇāti"),
    ("dā", "dehi dadātu dadāti yaccha yacchatu yacchati"),
    ("ānī", "ānaya ānayatu ānayati"),
    ("gam", "gaccha gacchatu gacchati"),
    ("parivṛt", "parivartaya parivartayatu parivartayati"),
];

/// Singular case endings of the two most common kinds of noun: rāma and patra (-a), and mālā (-ā).
const ENDINGS: [(&str, Role, &str); 13] = [
    ("āyai", Role::Sampradana, "ā"),
    ("āyām", Role::Adhikarana, "ā"),
    ("āyāḥ", Role::Apadana, "ā"),
    ("ayā", Role::Karana, "ā"),
    ("ām", Role::Karma, "ā"),
    ("āya", Role::Sampradana, "a"),
    ("ena", Role::Karana, "a"),
    ("eṇa", Role::Karana, "a"),
    ("āt", Role::Apadana, "a"),
    ("am", Role::Karma, "a"),
    ("aḥ", Role::Karta, "a"),
    ("e", Role::Adhikarana, "a"),
    ("ā", Role::Karta, "ā"),
];
const TIMES: [&str; 8] = ["adya", "śvaḥ", "adhunā", "idānīm", "prātaḥ", "sāyam", "rātrau", "pratidinam"];
const NOISE: [&str; 6] = ["kṛpayā", "bhoḥ", "api", "ca", "tu", "eva"];
const NOT: [&str; 3] = ["mā", "na", "no"];

static IS_SANSKRIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{Script=Devanagari}āīūṛṝṅñṭḍṇśṣḥṃ]").unwrap());
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{M}']+").unwrap());

fn find(table: &[(char, &'static str)], letter: char) -> Option<&'static str> {
    table.iter().find(|(from, _)| *from == letter).map(|(_, to)| *to)
}

/// Devanagari to IAST, the usual way to write Sanskrit in Latin letters. Other text stays as it is.
pub fn to_iast(text: &str) -> String {
    let mut out = String::new();
    let mut letters = text.nfc().peekable();
    while let Some(letter) = letters.next() {
        if let Some(consonant) = find(CONSONANTS, letter) {
            out.push_str(consonant);
            if letters.peek().and_then(|&next| find(SIGNS, next)).is_none() {
                out.push('a');
            }
        } else {
            match [VOWELS, SIGNS, OTHERS].iter().find_map(|table| find(table, letter)) {
                Some(latin) => out.push_str(latin),
                None => out.push(letter),
            }
        }
    }
    out
}

fn root_of(word: &str) -> Option<&'static str> {
    VERBS.iter().find(|(_, forms)| forms.split(' ').any(|form| form == word)).map(|(root, _)| *root)
}

/// Reads a simple Sanskrit sentence, or gives `None` if it holds no Sanskrit verb that Dhatu knows.
pub fn read_sanskrit(text: &str) -> Option<Reading> {
    if !IS_SANSKRIT.is_match(text) {
        return None;
    }
    let text = to_iast(text).to_lowercase();
    // Before a pause or a vowel "patram" keeps its m, and elsewhere it is written with a dot. Both are the same word.
    let list: Vec<String> = WORD.find_iter(&text).map(|word| word.as_str().strip_suffix('ṃ').map_or_else(|| word.as_str().to_string(), |start| format!("{start}m"))).collect();
    let (verb, root) = list.iter().find_map(|word| Some((word, root_of(word)?)))?;

    let is_not = |word: &String| NOT.contains(&word.as_str());
    let mut reading = Reading { root: Some(root.to_string()), verb: Some(verb.clone()), is_negated: list.iter().any(is_not), ..Reading::default() };
    let mut times: Vec<&str> = Vec::new();
    for word in &list {
        if word == verb || is_not(word) || NOISE.contains(&word.as_str()) {
            continue;
        }
        if TIMES.contains(&word.as_str()) {
            times.push(word);
            continue;
        }
        // The ending says the role, so the order of the words doesn't matter.
        let size = word.chars().count();
        let ending = ENDINGS.iter().find(|(ending, ..)| size > ending.chars().count() + 1 && word.ends_with(ending));
        if let Some((ending, role, stem)) = ending {
            reading.roles.entry(*role).or_insert_with(|| format!("{}{stem}", &word[..word.len() - ending.len()]));
        }
    }
    reading.time = Some(times.join(" ")).filter(|time| !time.is_empty());
    Some(reading)
}
