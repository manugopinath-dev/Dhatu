use std::collections::HashMap;
use std::sync::LazyLock;

use crate::tables::{IRREGULAR, VERBS};

const ENDINGS: [&str; 5] = ["ing", "ed", "es", "s", "d"];

static BY_VERB: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| VERBS.iter().copied().collect());
static BASE_OF: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| IRREGULAR.iter().copied().collect());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoundRoot {
    pub root: &'static str,
    /// How many words the verb has: 1, or 2 as in "turn on".
    pub length: usize,
}

/// The forms a verb may have been written from: "scheduling" gives "schedul" and "schedule".
fn base_forms(word: &str) -> Vec<String> {
    let mut forms = vec![word.to_string()];
    if let Some(base) = BASE_OF.get(word) {
        forms.push(base.to_string());
    }
    for ending in ENDINGS {
        let Some(stem) = word.strip_suffix(ending) else { continue };
        if stem.chars().count() < 2 {
            continue;
        }
        forms.push(stem.to_string());
        forms.push(format!("{stem}e"));
        let mut back = stem.chars().rev();
        if let (Some(last), true) = (back.next(), back.next() == stem.chars().last()) {
            forms.push(stem[..stem.len() - last.len_utf8()].to_string());
        }
    }
    forms
}

/// The root of an English verb, which may be two words long. `next` is the word after it.
pub fn find_root(word: &str, next: Option<&str>) -> Option<FoundRoot> {
    let forms = base_forms(word);
    let pair = next.filter(|next| !next.is_empty()).and_then(|next| forms.iter().find_map(|form| BY_VERB.get(format!("{form} {next}").as_str())));
    if let Some(root) = pair {
        return Some(FoundRoot { root, length: 2 });
    }
    forms.iter().find_map(|form| BY_VERB.get(form.as_str())).map(|root| FoundRoot { root, length: 1 })
}
