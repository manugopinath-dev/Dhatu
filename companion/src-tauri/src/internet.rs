//! The only place that uses the internet. It gets the signed list of books and the books in it, and only when someone taps a button.
//! It sends nothing about the person or the questions. `companion_core::updates` decides what to believe.
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use companion_core::updates::{hash_of, Listed, LARGEST_LIST};
use ureq::{Agent, Body};

/// The number at the end is the layout of the files. An app that reads another layout looks in another place.
pub const PLACE: &str = "https://github.com/manugopinath-dev/Dhatu/releases/download/books-1";
const OFFLINE: &str = "The books could not be reached. Please check the internet and try again.";

// Deprecated because it can't resist quantum computers. What arrives is public, and its signature protects it.
#[allow(deprecated)]
fn get(url: &str, seconds: u64) -> Result<Body, String> {
    // It fails only when it was done before.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent: Agent = Agent::config_builder()
        .https_only(!cfg!(test))
        .user_agent("dhatu-companion")
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(Some(Duration::from_secs(seconds)))
        .build()
        .into();
    match agent.get(url).call() {
        Ok(answer) => Ok(answer.into_body()),
        Err(ureq::Error::StatusCode(404)) => Err("There are no books to download yet.".into()),
        Err(problem) => {
            eprintln!("{url}: {problem}");
            Err(OFFLINE.into())
        }
    }
}

pub fn list(place: &str) -> Result<String, String> {
    get(&format!("{place}/books.txt"), 60)?.with_config().limit(LARGEST_LIST as u64).read_to_string().map_err(|_| OFFLINE.into())
}

/// Saves a book in `part`. It fails when a single byte is different from what the list says.
pub fn book(place: &str, book: &Listed, part: &Path, mut on_progress: impl FnMut(f64)) -> Result<(), String> {
    // One more byte than there should be is enough to see that it's the wrong file.
    let mut body = get(&format!("{place}/{}", book.asset()), 30 * 60)?.into_reader().take(book.size + 1);
    let mut file = File::create(part).map_err(|error| error.to_string())?;
    let mut piece = vec![0; 256 * 1024];
    let mut size = 0;
    loop {
        let read = body.read(&mut piece).map_err(|_| OFFLINE)?;
        if read == 0 {
            break;
        }
        file.write_all(&piece[..read]).map_err(|error| format!("The book could not be saved: {error}"))?;
        size += read as u64;
        on_progress((size as f64 / book.size as f64).min(1.0));
    }
    drop(file);
    let is_same = size == book.size && File::open(part).and_then(hash_of).is_ok_and(|hash| hash == book.sha256);
    if is_same { Ok(()) } else { Err(format!("{} did not arrive as its maker signed it, so it was not used. Please try again.", book.title)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    /// Answers every request with the same bytes.
    fn serve(status: &'static str, bytes: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let place = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                    if line.unwrap().is_empty() { break }
                }
                let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", bytes.len()).and_then(|()| stream.write_all(bytes));
            }
        });
        place
    }

    /// `cargo test -- --ignored` asks GitHub itself.
    #[test]
    #[ignore = "needs the internet"]
    fn reaches_github() {
        assert_ne!(list(PLACE).err().as_deref(), Some(OFFLINE));
    }

    #[test]
    fn uses_only_the_bytes_in_the_list() {
        let listed = Listed { file: "a.dhatu".into(), title: "A".into(), size: 3, sha256: hash_of(&b"abc"[..]).unwrap() };
        let part = std::env::temp_dir().join(format!("companion-internet-{}", std::process::id()));
        let mut seen = 0.0;
        book(&serve("200 OK", b"abc"), &listed, &part, |done| seen = done).unwrap();
        assert_eq!((std::fs::read(&part).unwrap(), seen), (b"abc".to_vec(), 1.0));
        for bytes in [&b"abd"[..], b"ab", b"abcd"] {
            assert!(book(&serve("200 OK", bytes), &listed, &part, |_| ()).unwrap_err().contains("signed"));
        }
        std::fs::remove_file(part).unwrap();
        assert_eq!(list(&serve("200 OK", b"hello")).unwrap(), "hello");
        assert!(list(&serve("404 Not Found", b"")).unwrap_err().contains("yet"));
        assert!(list(&serve("200 OK", &[b'a'; LARGEST_LIST + 1])).is_err());
        assert_eq!(list("http://127.0.0.1:1").unwrap_err(), OFFLINE);
    }
}
