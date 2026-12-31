//! Newer books from the internet. Whoever makes them signs a list of the files, and the app believes nothing without that signature,
//! so it doesn't matter who carries the list or the files. This part has no network: it only checks what arrived.
use std::io::Read;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Before every list that is signed, so that a signature for something else never fits a list.
const PURPOSE: &[u8] = b"dhatu companion books 1\n";
const LARGEST: u64 = 2_000_000_000;
pub const LARGEST_LIST: usize = 200_000;

/// A file in the list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listed {
    /// Its name on the phone, such as `bhagavadgita.dhatu`.
    pub file: String,
    pub title: String,
    pub size: u64,
    pub sha256: String,
}

impl Listed {
    /// Its name on the internet. Another version has another name, so an old list still finds its files.
    pub fn asset(&self) -> String {
        format!("{}.{}.dhatu", self.file.trim_end_matches(".dhatu"), &self.sha256[..12])
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookList {
    /// When it was signed, in seconds since 1970. The app never goes back to an earlier list.
    pub made: u64,
    pub books: Vec<Listed>,
}

impl BookList {
    /// The text to publish: the signature on the first line, and then the list.
    pub fn sign(&self, key: &SigningKey) -> Result<String, String> {
        self.check()?;
        let list = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        Ok(format!("{}\n{list}", to_hex(&key.sign(&signed(&list)).to_bytes())))
    }

    /// Reads a list that arrived. `newest` is the time of the newest one that this phone has seen.
    pub fn read(text: &str, key: &str, newest: u64) -> Result<Self, String> {
        const FAKE: &str = "The list of books isn't signed by its maker, so nothing was changed.";
        let key = from_hex(key.trim()).and_then(|key| VerifyingKey::from_bytes(&key).ok()).ok_or("This app has no key to check new books with.")?;
        let (signature, list) = text.split_once('\n').ok_or(FAKE)?;
        let signature = Signature::from_bytes(&from_hex(signature).ok_or(FAKE)?);
        // The strict check also refuses weak keys.
        key.verify_strict(&signed(list), &signature).map_err(|_| FAKE)?;
        let list: Self = serde_json::from_str(list).map_err(|_| "The list of books is for a newer app. Please update the app.")?;
        list.check()?;
        if list.made < newest {
            return Err("The list of books is older than the one this phone has seen, so nothing was changed.".into());
        }
        Ok(list)
    }

    fn check(&self) -> Result<(), String> {
        for (i, book) in self.books.iter().enumerate() {
            let is_hash = from_hex::<32>(&book.sha256).is_some();
            if !is_name(&book.file) || !is_hash || book.size == 0 || book.size > LARGEST || book.title.is_empty() || book.title.chars().count() > 200 || book.title.chars().any(char::is_control) {
                return Err(format!("The list of books has a wrong entry, number {}.", i + 1));
            }
            // Some phones and computers don't tell "A" from "a" in a file name.
            if self.books[..i].iter().any(|other| other.file.eq_ignore_ascii_case(&book.file)) {
                return Err(format!("{} is in the list of books twice.", book.file));
            }
        }
        Ok(())
    }
}

/// The name of a file comes from outside, so it can't be a path to another place.
pub fn is_name(name: &str) -> bool {
    name.strip_suffix(".dhatu").is_some_and(|stem| !stem.is_empty() && stem.len() < 100 && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

/// The SHA-256 of a file.
pub fn hash_of(mut file: impl Read) -> std::io::Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash)?;
    Ok(to_hex(&hash.finalize()))
}

fn signed(list: &str) -> Vec<u8> {
    [PURPOSE, list.as_bytes()].concat()
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Only small letters, so that a hash has one way to be written.
pub fn from_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != N * 2 || !text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut bytes = [0; N];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}
