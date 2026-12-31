//! Asks the companion on a computer: `cargo run --example ask -- bhagavadgita.dhatu "What does the Gita say about anger?"`
use companion_core::{Companion, Date, Library, Parts};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (files, questions): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|arg| std::path::Path::new(arg).is_file());
    let mut library = Library::default();
    for file in files {
        library.add(file.as_ref())?;
    }
    let mut companion = Companion::new(library, Some(Parts::starter()));
    companion.today = std::env::var("TODAY").ok().and_then(|today| Date::read(&today));
    for text in questions {
        let start = std::time::Instant::now();
        let reply = companion.say(&text)?;
        println!("> {text}  ({} ms)\n{}\n", start.elapsed().as_millis(), serde_json::to_string_pretty(&reply)?);
    }
    Ok(())
}
