use companion_core::updates::{hash_of, is_name, to_hex, BookList, Listed};
use ed25519_dalek::SigningKey;

fn key(seed: u8) -> (SigningKey, String) {
    let key = SigningKey::from_bytes(&[seed; 32]);
    let public = to_hex(key.verifying_key().as_bytes());
    (key, public)
}

fn list(made: u64, file: &str) -> BookList {
    BookList { made, books: vec![Listed { file: file.into(), title: "Gita".into(), size: 3, sha256: hash_of(&b"abc"[..]).unwrap() }] }
}

#[test]
fn takes_only_what_its_maker_signed() {
    let (secret, public) = key(1);
    let text = list(100, "gita.dhatu").sign(&secret).unwrap();
    let read = BookList::read(&text, &public, 100).unwrap();
    assert_eq!(read, list(100, "gita.dhatu"));
    assert_eq!(read.books[0].asset(), "gita.ba7816bf8f01.dhatu");

    for changed in [text.replace("\"size\": 3", "\"size\": 4"), text.replace("Gita", "Gitb"), format!("{text} "), text[1..].to_string(), text.split_once('\n').unwrap().1.to_string(), String::new()] {
        assert!(BookList::read(&changed, &public, 0).unwrap_err().contains("isn't signed"), "{changed}");
    }
    assert!(BookList::read(&text, &key(2).1, 0).is_err(), "someone else's key");
    assert!(BookList::read(&text, "", 0).is_err(), "no key");
    // Such a weak key would fit many signatures.
    let weak = format!("01{}", "00".repeat(31));
    assert!(BookList::read(&format!("01{}\n{{}}", "00".repeat(63)), &weak, 0).is_err());
}

#[test]
fn never_goes_back() {
    let (secret, public) = key(1);
    let text = list(100, "gita.dhatu").sign(&secret).unwrap();
    assert!(BookList::read(&text, &public, 101).unwrap_err().contains("older"));
}

#[test]
fn refuses_wrong_entries() {
    let (secret, _) = key(1);
    let mut twice = list(1, "gita.dhatu");
    twice.books.push(list(1, "Gita.dhatu").books.remove(0));
    assert!(twice.sign(&secret).is_err());
    for name in ["../a.dhatu", "a/b.dhatu", ".dhatu", "a.sqlite", "a.dhatu/..", "a\\b.dhatu"] {
        assert!(!is_name(name), "{name}");
        assert!(list(1, name).sign(&secret).is_err(), "{name}");
    }
    assert!(is_name("mahabharata-01.dhatu"));
    let mut wrong = list(1, "gita.dhatu");
    wrong.books[0].sha256 = "é".repeat(32);
    assert!(wrong.sign(&secret).is_err());
}
