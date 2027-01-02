use std::sync::LazyLock;

use indexmap::IndexSet;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::roots::find_root;

static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{M}\p{N}']+").unwrap());

/// Every sentence goes through this once, before anything reads it. "Asha.", "Asha।", "Asha 。" and "“Asha”!"
/// all become "Asha". It does the same as `clean` in `src/text.ts`.
pub fn clean(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for letter in text.nfc() {
        match letter {
            // Nobody sees these, but copied text has them.
            '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2060}' | '\u{feff}' => {}
            '’' => plain.push('\''),
            '"' | '“' | '”' | '„' | '«' | '»' | '「' | '」' | '『' | '』' => plain.push(' '),
            '।' | '॥' | '。' | '｡' | '۔' | '…' => plain.push_str(". "),
            '！' => plain.push_str("! "),
            '？' | '؟' => plain.push_str("? "),
            '；' | '؛' => plain.push_str("; "),
            '，' | '、' | '､' | '،' => plain.push_str(", "),
            // "5：30" stays one word.
            '：' => plain.push(':'),
            '．' => plain.push('.'),
            _ => plain.push(letter),
        }
    }
    let is_sign = |c: char| ".,!?;:".contains(c);
    let mut out = String::with_capacity(plain.len());
    for part in plain.split_whitespace() {
        // A sign on its own belongs to the word before it.
        if !out.is_empty() && !part.chars().all(is_sign) {
            out.push(' ');
        }
        out.push_str(part);
    }
    out.truncate(out.trim_end_matches(|c: char| c == ' ' || is_sign(c)).len());
    out
}

/// Lowercase words. Marks stay with their letters, so Hindi and Tamil words are not cut apart.
pub fn words(text: &str) -> Vec<String> {
    let text = clean(text).to_lowercase();
    WORD.find_iter(&text).map(|word| word.as_str().to_string()).collect()
}

/// What the model looks at: words, verb roots, pairs of neighbours, and short pieces that survive typos and endings.
pub fn features(text: &str) -> Vec<String> {
    let list = words(text);
    let mut found: IndexSet<String> = list.iter().cloned().collect();
    for (i, word) in list.iter().enumerate() {
        let next = list.get(i + 1).map(String::as_str);
        if let Some(next) = next {
            found.insert(format!("{word} {next}"));
        }
        if let Some(root) = find_root(word, next) {
            found.insert(format!("√{}", root.root));
        }
        let padded: Vec<char> = format!("^{word}$").chars().collect();
        for size in [3, 4] {
            for piece in padded.windows(size) {
                found.insert(format!("#{}", piece.iter().collect::<String>()));
            }
        }
    }
    found.into_iter().collect()
}
