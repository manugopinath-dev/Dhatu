use std::sync::LazyLock;

use indexmap::IndexSet;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::roots::find_root;

static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{M}\p{N}']+").unwrap());

/// Lowercase words. Marks stay with their letters, so Hindi and Tamil words are not cut apart.
pub fn words(text: &str) -> Vec<String> {
    let text = text.nfc().collect::<String>().replace('’', "'").to_lowercase();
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
