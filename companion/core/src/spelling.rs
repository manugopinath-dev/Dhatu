//! The same spelling rules as `common.py`, which builds the library. They have to stay the same.
use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Kṛṣṇa becomes Krsna.
pub fn strip_marks(text: &str) -> String {
    text.nfd().filter(|&c| !is_combining_mark(c)).collect()
}

/// Kṛṣṇa becomes krishna, the way people type it in English.
pub fn popular(text: &str) -> String {
    let mut out = text.to_lowercase().replace("cch", "ch").replace("ch", "\0").replace('c', "ch").replace('\0', "ch");
    for (from, to) in [("ṛ", "ri"), ("ṝ", "ri"), ("ś", "sh"), ("ṣ", "sh"), ("ṃ", "m"), ("ḥ", "h")] {
        out = out.replace(from, to);
    }
    strip_marks(&out)
}

// Vowel signs belong to the word, and an underscore doesn't.
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{M}\p{N}]+").unwrap());

pub fn words(text: &str) -> Vec<String> {
    let text: String = text.nfc().collect();
    WORD.find_iter(&text.to_lowercase()).map(|word| word.as_str().to_string()).collect()
}

pub fn is_tamil(text: &str) -> bool {
    text.chars().any(|c| ('\u{b80}'..='\u{bff}').contains(&c))
}
pub fn is_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c))
}
