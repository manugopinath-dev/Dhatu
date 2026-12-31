use serde::Serialize;

use crate::spelling::{is_devanagari, is_tamil, words};

/// The books people ask for by name. Any other book is found by its name in the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Book {
    Gita,
    Ramayana,
    Mahabharata,
    Rigveda,
    Kural,
}

/// How each book's name starts, in every language. Hindi and Tamil put endings after it.
const BOOKS: [(Book, &[&str]); 5] = [
    (Book::Gita, &["gita", "geeta", "geetha", "bhagavadgita", "bhagavadgītā", "गीता", "भगवद्गीता", "கீதை", "பகவத்கீதை"]),
    (Book::Ramayana, &["ramayan", "rāmāyaṇa", "रामायण", "ராமாயண", "இராமாயண"]),
    (Book::Mahabharata, &["mahabharat", "mahābhārata", "महाभारत", "மகாபாரத", "மஹாபாரத"]),
    (Book::Rigveda, &["rigved", "rgveda", "ṛgveda", "ऋग्वेद", "ரிக்வேத", "இருக்குவேத"]),
    (Book::Kural, &["kural", "thirukkural", "tirukkural", "thirukural", "tirukural", "तिरुक्कुरल", "तिरुकुरल", "திருக்குறள", "குறள"]),
];
/// Words that go with a name and say nothing more.
const BOOK_HELPERS: [&str; 6] = ["bhagavad", "bhagwad", "bhagavat", "भगवद्", "பகவத்", "shrimad"];

const CHAPTER: [&str; 6] = ["chapter", "ch", "adhyay", "अध्याय", "அத்தியாய", "அதிகார"];
const VERSE: [&str; 14] = ["verse", "shlok", "slok", "sloka", "couplet", "श्लोक", "मंत्र", "दोहा", "ஸ்லோக", "சுலோக", "ஸ்லோகம்", "செய்யுள", "பாடல", "குறள"];
const ABOUT: [&str; 7] = ["about", "regarding", "concerning", "बारे", "विषय", "பற்றி", "குறித்து"];
const MEANING: [&str; 9] = ["mean", "define", "definition", "explain", "मतलब", "अर्थ", "மீனிங்", "அர்த்த", "பொருள"];
const NEXT: [&str; 5] = ["next", "अगला", "अगली", "आगे", "அடுத்த"];
const PREVIOUS: [&str; 5] = ["previous", "पिछला", "पिछली", "पिछले", "முந்தைய"];

/// Words that carry no topic. The English, Hindi and Tamil lists of `ask.py`, and what people say when they ask.
const EMPTY: &str = "a an the of to in on at by for from with and or but not is are was were be been do does did have has had
you your i my me we our he his him she her it its they them their this that these those what which who whom whose
when where why how can could should would will shall may might must about say says said tell any all there as if than
then so no nor never into upon thou thy thee sanskrit text texts verse verses anything something word words term book books old ancient
please open show read give find teach teaches know want hear quote written wrote mentioned mention everything
का के की को में से पर है हैं था थे थी और या एक यह वह ये वे क्या कौन कब कहाँ क्यों कैसे ने भी ही तो जो कि हो होता होती होते
करता करते करना लिए बारे बताओ अपने अपना अपनी तक किस किसने कहा गया गई लिखा कहते कहती कहता शब्द सुनाओ पढ़ो दिखाओ ग्रंथ ग्रंथों पुराने प्राचीन मुझे कुछ विषय बताइए बताएं सुनाइए सुनाओ पढ़कर
என்ன யார் எப்போது எங்கே ஏன் எப்படி எது ஒரு இந்த அந்த மற்றும் பற்றி என்று அது இது என்றால் என்ற சொல் சொல்லு சொல்லின் சொல்கிறது சொல்கின்றன சொல்லப்பட்டுள்ளது
கூறுகிறது கூறுகின்றன பழைய நூல்கள் நூல்களில் குறித்து வார்த்தை வார்த்தையின் என்பதன் காட்டு படி எனக்கு";

/// What a sentence asks the library for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Question {
    /// A numbered verse. The numbers go from large to small, such as chapter and verse.
    Numbered { book: Book, numbers: Vec<u32> },
    /// The verse after or before the last one.
    Step { forward: bool },
    /// What a word means.
    Meaning { word: String },
    /// What the books, or one of them, say about something.
    About { book: Option<Book>, topic: Vec<String> },
}

fn starts(word: &str, list: &[&str]) -> bool {
    list.iter().any(|start| word.starts_with(start))
}

/// The book that a word names. English words have to match closely, because they have no endings.
fn book_of(word: &str) -> Option<Book> {
    let long = |start: &&str| word.starts_with(*start) && (is_tamil(word) || is_devanagari(word) || word.chars().count() <= start.chars().count() + 2);
    BOOKS.iter().find(|(_, names)| names.iter().any(|name| long(&name))).map(|(book, _)| *book)
}

/// From one to twenty, as in "chapter four", "चौथा अध्याय" and "நான்காம் அத்தியாயம்". A word starts with one of its forms.
const NUMBERS: [&[&str]; 20] = [
    &["first", "one", "पहल", "एक", "முதல", "ஒன்ற"],
    &["second", "two", "दूसर", "दो", "இரண்ட"],
    &["third", "three", "तीसर", "तीन", "மூன்ற"],
    &["fourth", "four", "चौथ", "चार", "நான்க", "நாலாவது"],
    &["fifth", "five", "पाँच", "पांच", "ஐந்த"],
    &["sixth", "six", "छठ", "छह", "ஆறா", "ஆறு"],
    &["seventh", "seven", "सात", "ஏழ"],
    &["eighth", "eight", "आठ", "எட்ட"],
    &["ninth", "nine", "नौ", "नव", "ஒன்பத"],
    &["tenth", "ten", "दस", "பத்த"],
    &["eleventh", "eleven", "ग्यारह", "பதினொன்ற", "பதினோர"],
    &["twelfth", "twelve", "बारह", "பன்னிரண்ட"],
    &["thirteenth", "thirteen", "तेरह", "பதின்மூன்ற"],
    &["fourteenth", "fourteen", "चौदह", "பதினான்க"],
    &["fifteenth", "fifteen", "पंद्रह", "पन्द्रह", "பதினைந்த"],
    &["sixteenth", "sixteen", "सोलह", "பதினாற"],
    &["seventeenth", "seventeen", "सत्रह", "பதினேழ"],
    &["eighteenth", "eighteen", "अठारह", "பதினெட்ட"],
    &["nineteenth", "nineteen", "उन्नीस", "பத்தொன்பத"],
    &["twentieth", "twenty", "बीस", "இருபத"],
];
const TENS: [(&str, u32); 8] = [("twent", 20), ("thirt", 30), ("fort", 40), ("fift", 50), ("sixt", 60), ("sevent", 70), ("eight", 80), ("ninet", 90)];

/// A number written as a word. Hindi and Tamil put endings after it, and Hindi has only a few.
fn spelled(word: &str) -> Option<u32> {
    let is_form = |form: &&str| {
        let rest = word.strip_prefix(*form)?;
        let is_whole = if is_tamil(word) { true } else if is_devanagari(word) { rest.chars().count() <= 3 } else { rest.is_empty() };
        is_whole.then_some(())
    };
    if let Some(at) = NUMBERS.iter().position(|forms| forms.iter().any(|form| is_form(&form).is_some())) {
        return Some(at as u32 + 1);
    }
    TENS.iter().find(|(ten, _)| word.strip_prefix(ten).is_some_and(|end| end == "y" || end == "ieth")).map(|(_, value)| *value)
}

/// "Thirty two" is one number. Only words next to a name such as "chapter" or "verse" count, so "one" stays a word elsewhere.
fn with_digits(list: &[String]) -> Vec<String> {
    let is_name = |at: Option<usize>| at.and_then(|at| list.get(at)).is_some_and(|word| starts(word, &CHAPTER) || starts(word, &VERSE) || book_of(word) == Some(Book::Kural));
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < list.len() {
        let Some(value) = spelled(&list[i]) else {
            out.push(list[i].clone());
            i += 1;
            continue;
        };
        let unit = list.get(i + 1).and_then(|next| spelled(next)).filter(|unit| *unit < 10 && value >= 20 && value % 10 == 0);
        let size = 1 + usize::from(unit.is_some());
        if is_name(i.checked_sub(1)) || is_name(Some(i + size)) {
            out.push((value + unit.unwrap_or(0)).to_string());
        } else {
            out.extend_from_slice(&list[i..i + size]);
        }
        i += size;
    }
    out
}

/// The number at the start of a word: 10 in "10th", "१०वां" and "10வது".
pub(crate) fn number_of(word: &str) -> Option<u32> {
    let digits: String = word.chars().map_while(|c| {
        let zero = [0x30, 0x966, 0xbe6].into_iter().find(|zero| (*zero..zero + 10).contains(&(c as u32)))?;
        char::from_digit(c as u32 - zero, 10)
    }).collect();
    digits.parse().ok()
}

pub(crate) fn is_empty(word: &str) -> bool {
    EMPTY.split_whitespace().any(|empty| empty == word)
}

/// Reads a question in English, Hindi or Tamil. `is_sure` says that it can only be meant for the library.
pub fn understand(text: &str) -> (Question, bool) {
    let list = words(text);
    let book = list.iter().find_map(|word| book_of(word));
    let numbers = numbers_in(&with_digits(&list));
    if let Some(book) = book.filter(|_| !numbers.is_empty()) {
        return (Question::Numbered { book, numbers }, true);
    }
    let topic: Vec<String> = list
        .iter()
        .filter(|word| !is_empty(word) && book_of(word).is_none() && !BOOK_HELPERS.contains(&word.as_str()))
        .cloned()
        .collect();

    let is_about = list.iter().any(|word| starts(word, &ABOUT));
    if book.is_none() && !is_about && list.len() <= 4 {
        for (step, forward) in [(NEXT, true), (PREVIOUS, false)] {
            let is_rest = |word: &String| starts(word, &step) || starts(word, &VERSE) || starts(word, &["one"]);
            if list.iter().any(|word| starts(word, &step)) && topic.iter().all(is_rest) {
                return (Question::Step { forward }, true);
            }
        }
    }
    if !is_about && list.iter().any(|word| starts(word, &MEANING)) {
        // In "what is the meaning of artha", the last word that isn't about meaning is the one.
        if let Some(word) = topic.iter().rfind(|word| !starts(word, &MEANING)) {
            return (Question::Meaning { word: word.clone() }, true);
        }
    }
    // "What is moksha", "मोक्ष क्या है" and "மோட்சம் என்றால் என்ன" ask about one word too.
    let asks_what = list.iter().any(|word| ["what", "क्या", "என்ன"].contains(&word.as_str()));
    let has_is = list.iter().any(|word| ["is", "है", "என்றால்"].contains(&word.as_str()));
    if let ([word], None, false, true, true) = (&topic[..], book, is_about, asks_what, has_is) {
        // The clock and the weather are for others, so this isn't sure.
        return (Question::Meaning { word: word.clone() }, false);
    }
    let is_library = book.is_some() || is_about || list.iter().any(|word| ["books", "texts", "verses", "ग्रंथ", "ग्रंथों", "நூல்கள்", "நூல்களில்"].contains(&word.as_str()));
    (Question::About { book, topic }, is_library)
}

/// "Verse 20 of chapter 10" gives 10 and 20.
fn numbers_in(list: &[String]) -> Vec<u32> {
    let mut found: Vec<(u32, u8)> = Vec::new();
    let mut used = None;
    for (i, word) in list.iter().enumerate() {
        let Some(number) = number_of(word) else { continue };
        let rank = |at: usize| list.get(at).and_then(|near| if starts(near, &CHAPTER) { Some(0) } else if starts(near, &VERSE) && book_of(near).is_none() { Some(1) } else { None });
        // The name stands before the number in "अध्याय 2" and after it in "10वां अध्याय".
        let near = i.checked_sub(1).filter(|&at| Some(at) != used && rank(at).is_some()).or(Some(i + 1).filter(|&at| rank(at).is_some()));
        used = near.or(used);
        found.push((number, near.and_then(rank).unwrap_or(0)));
    }
    let is_named = found.iter().any(|(_, rank)| *rank == 1) && found.iter().any(|(_, rank)| *rank == 0);
    if is_named {
        found.sort_by_key(|(_, rank)| *rank);
    }
    found.into_iter().map(|(number, _)| number).collect()
}
