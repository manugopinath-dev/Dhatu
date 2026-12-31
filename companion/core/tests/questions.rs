use companion_core::{understand, Book, Question};
use Book::*;

fn verse(book: Book, numbers: &[u32]) -> Question {
    Question::Numbered { book, numbers: numbers.to_vec() }
}
fn about(book: Option<Book>, topic: &str) -> Question {
    Question::About { book, topic: topic.split_whitespace().map(String::from).collect() }
}
fn meaning(word: &str) -> Question {
    Question::Meaning { word: word.into() }
}

/// The 26 questions that the tiny models were tested with.
#[test]
fn understands_english_hindi_and_tamil() {
    let wanted = [
        ("Show me Bhagavad Gita 2.47", verse(Gita, &[2, 47])),
        ("What does the Gita say about anger?", about(Some(Gita), "anger")),
        ("read kural 391", verse(Kural, &[391])),
        ("What is the meaning of the word karma?", meaning("karma")),
        ("Tell me what the Mahabharata says on forgiveness", about(Some(Mahabharata), "forgiveness")),
        ("chapter 10 verse 20 from the Gita please", verse(Gita, &[10, 20])),
        ("Is there anything about rain in the Rigveda?", about(Some(Rigveda), "rain")),
        ("what does dhatu mean", meaning("dhatu")),
        ("What do the ancient books teach about learning?", about(None, "learning")),
        ("What did Rama say about truth in the Ramayana?", about(Some(Ramayana), "rama truth")),
        ("गीता अध्याय 2 श्लोक 47 सुनाओ", verse(Gita, &[2, 47])),
        ("गीता में क्रोध के बारे में क्या लिखा है?", about(Some(Gita), "क्रोध")),
        ("कर्म का मतलब क्या है?", meaning("कर्म")),
        ("महाभारत में क्षमा के बारे में बताओ", about(Some(Mahabharata), "क्षमा")),
        ("पुराने ग्रंथ पानी के बारे में क्या कहते हैं?", about(None, "पानी")),
        ("गीता का 10वां अध्याय, 20वां श्लोक", verse(Gita, &[10, 20])),
        ("रामायण में सत्य पर क्या कहा गया है?", about(Some(Ramayana), "सत्य")),
        ("योग शब्द का अर्थ बताओ", meaning("योग")),
        ("திருக்குறள் 391 சொல்லு", verse(Kural, &[391])),
        ("திருக்குறள் கல்வி பற்றி என்ன சொல்கிறது?", about(Some(Kural), "கல்வி")),
        ("கர்மா என்றால் என்ன அர்த்தம்?", meaning("கர்மா")),
        ("கீதையில் கோபம் பற்றி என்ன சொல்லப்பட்டுள்ளது?", about(Some(Gita), "கோபம்")),
        ("கீதை அத்தியாயம் 2 ஸ்லோகம் 47", verse(Gita, &[2, 47])),
        ("மகாபாரதத்தில் மன்னிப்பு பற்றி சொல்", about(Some(Mahabharata), "மன்னிப்பு")),
        ("பழைய நூல்கள் மழை பற்றி என்ன சொல்கின்றன?", about(None, "மழை")),
        ("அறம் என்ற சொல்லின் பொருள் என்ன?", meaning("அறம்")),
    ];
    let wrong: Vec<_> = wanted.iter().filter(|(text, question)| understand(text).0 != *question).map(|(text, _)| (text, understand(text).0)).collect();
    assert!(wrong.is_empty(), "{} of {} wrong: {wrong:#?}", wrong.len(), wanted.len());
}

/// Questions that plain code got wrong at first.
#[test]
fn understands_spelled_numbers_and_short_questions() {
    let wanted = [
        ("open the gita at chapter eleven verse thirty two", verse(Gita, &[11, 32])),
        ("I want the first kural", verse(Kural, &[1])),
        ("मुझे गीता का चौथा अध्याय सातवाँ श्लोक पढ़कर सुनाइए", verse(Gita, &[4, 7])),
        ("கீதை நான்காம் அத்தியாயம் ஏழாவது ஸ்லோகம்", verse(Gita, &[4, 7])),
        ("verse 20 of chapter 10 in the gita", verse(Gita, &[10, 20])),
        ("गीता अध्याय २ श्लोक ४७", verse(Gita, &[2, 47])),
        ("could you explain the term prana", meaning("prana")),
        ("मोक्ष क्या होता है", meaning("मोक्ष")),
        ("மோட்சம் என்றால் என்ன", meaning("மோட்சம்")),
        ("பிராணன் என்பதன் அர்த்தம் சொல்", meaning("பிராணன்")),
        ("the next verse please", Question::Step { forward: true }),
        ("முந்தைய ஸ்லோகம்", Question::Step { forward: false }),
        // "One" isn't a number here.
        ("what does the gita say about the one self", about(Some(Gita), "one self")),
    ];
    let wrong: Vec<_> = wanted.iter().filter(|(text, question)| understand(text).0 != *question).map(|(text, _)| (text, understand(text).0)).collect();
    assert!(wrong.is_empty(), "{} of {} wrong: {wrong:#?}", wrong.len(), wanted.len());
}
