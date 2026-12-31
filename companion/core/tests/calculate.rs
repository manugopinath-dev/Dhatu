use companion_core::{clock, Calculations, Date, Places, Subject, When};

const FILE: &str = include_str!("../../calculations/suryasiddhanta.json");

fn answer(tool: &str, date: Date) -> String {
    answer_at(tool, &When { date, time: None, place: None })
}

fn answer_at(tool: &str, when: &When) -> String {
    let all = &Calculations::starter()[0];
    all.work(all.tools.iter().find(|one| one.name == tool).unwrap(), when).unwrap().answer
}

#[test]
fn reads_what_comes_with_the_app() {
    assert!(Subject::starter().iter().any(|subject| subject.has("ramayana-ba.dhatu") && !subject.has("ramayanasomething.dhatu")));
    assert_eq!(Calculations::starter().len(), 1);
    let subjects = Subject::starter();
    for tool in &Calculations::starter()[0].tools {
        assert!(tool.only.iter().all(|only| subjects.iter().any(|subject| subject.title == *only)), "{}", tool.name);
        assert!(tool.needs.iter().all(|need| ["time", "place"].contains(&need.as_str())), "{}", tool.name);
    }
}

/// New and full moons from modern almanacs, at 6 in the morning in Ujjain. The book may be one tithi away.
#[test]
fn agrees_with_the_sky() {
    let tithis = |year, month, day| answer("tithi", Date::new(year, month, day).unwrap());
    // Eclipses need a new or a full moon: 11 August 1999, 22 July 2009, 8 April 2024; 28 July 2018.
    for (year, month, day) in [(1999, 8, 11), (2009, 7, 22), (2024, 4, 8)] {
        let tithi = tithis(year, month, day);
        assert!(["Amavasya", "Krishna Chaturdashi", "Shukla Pratipad"].iter().any(|near| tithi.contains(near)), "{tithi}");
    }
    let tithi = tithis(2018, 7, 28);
    assert!(["Purnima", "Shukla Chaturdashi", "Krishna Pratipad"].iter().any(|near| tithi.contains(near)), "{tithi}");
    for (date, day) in [((2026, 12, 31), "Thursday"), ((1947, 8, 15), "Friday"), ((2000, 2, 29), "Tuesday"), ((1, 1, 1), "Monday")] {
        assert!(answer("weekday", Date::new(date.0, date.1, date.2).unwrap()).ends_with(&format!("{day}.")));
    }
    // Makara Sankranti.
    assert!(answer("sun_sign", Date::new(2026, 1, 13).unwrap()).contains("Dhanus"));
    assert!(answer("sun_sign", Date::new(2026, 1, 16).unwrap()).contains("Makara"));
}

/// The signs come from modern positions of the planets, and the houses count from the rising sign.
#[test]
fn draws_a_birth_chart() {
    let places = Places::starter();
    let place = places.find(&["chennai".into()]).0;
    let place = place.as_ref();
    let when = When { date: Date::new(2000, 1, 1).unwrap(), time: Some(12 * 60), place };
    let chart = answer_at("chart_with_houses", &when);
    for line in ["12:00 pm Indian time, Chennai", "Rising sign: Mina", "Sun: Dhanus (Sagittarius), house 10", "Moon: Tula", "Mars: Kumbha", "Mercury: Dhanus", "Jupiter: Mesha", "Venus: Vrishchika", "Saturn: Mesha (Aries), house 2, backwards", "Rahu: Karka", "Ketu: Makara"] {
        assert!(chart.contains(line), "{line} in {chart}");
    }
    let summer = When { date: Date::new(2026, 6, 21).unwrap(), time: None, place };
    assert_eq!(answer_at("day_length", &summer), "On 21 June 2026 the day in Chennai lasts 12 hours and 47 minutes.");
}

#[test]
fn reads_the_time_of_day() {
    for (text, minutes, rest) in [
        ("born 5:30 am in Madurai", Some(330), "born   in Madurai"),
        ("5.45 p.m. on 3.4.1990", Some(1065), "  on 3.4.1990"),
        ("12 am", Some(0), " "),
        ("12:15 pm", Some(735), " "),
        ("at 17:05", Some(1025), "at  "),
        ("7:10 in the evening", Some(1150), "  in the evening"),
        ("இரவு 12:20", Some(20), "இரவு  "),
        ("on 3.4.1990", None, "on 3.4.1990"),
    ] {
        let (time, left) = clock(text);
        assert_eq!((time.map(Result::unwrap), left.as_str()), (minutes, rest), "{text}");
    }
    for text in ["25:10", "13 pm", "5:75 am"] {
        assert!(clock(text).0.unwrap().is_err(), "{text}");
    }
}

#[test]
fn knows_which_days_exist() {
    assert!(Date::new(2024, 2, 29).is_some());
    for (year, month, day) in [(2023, 2, 29), (1900, 2, 29), (2026, 13, 1), (2026, 4, 31), (0, 1, 1), (2026, 1, 0)] {
        assert!(Date::new(year, month, day).is_none(), "{year} {month} {day}");
    }
}

/// The file may come from a stranger one day.
#[test]
fn refuses_what_is_not_plain_arithmetic() {
    let with = |sum: &str| Calculations::read(&FILE.replace("\"800 * 2\"", &format!("\"{sum}\"")));
    assert!(with("800 * 2").is_ok());
    let nines = "9".repeat(38);
    for sum in ["1 / 0", "1 % 0", "unknown + 1", "(1", "1 2", "", "system(1)", "1; 2", "sqrt(0 - 1)", "arc(99999)", "sine 5", &format!("{nines} * {nines}"), &"(".repeat(250)] {
        assert!(with(sum).is_err(), "{sum}");
    }
    assert!(Calculations::read(&FILE.replacen("\"v\": 1", "\"v\": 2", 1)).is_err());
    assert!(Calculations::read(&FILE.replacen("\"v\": 1", "\"v\": 1, \"code\": \"x\"", 1)).is_err());
    assert!(Calculations::read(&" ".repeat(300_000)).is_err());
}

#[test]
fn finds_towns() {
    let places = Places::starter();
    let find = |text: &str| places.find(&text.to_lowercase().replace(',', "").split(' ').map(String::from).collect::<Vec<_>>()).0.map(|place| format!("{}, {}", place.label, place.state));
    for (text, wanted) in [
        ("born in Baripada", Some("Baripada, Odisha")),
        ("Baripada, Orissa", Some("Baripada, Odisha")),
        ("born in Udaipur", Some("Udaipur, Udaipur, Rajasthan")),
        ("born in Udaipur, Tripura", Some("Udaipur, Tripura")),
        ("born in New Delhi, Delhi", Some("New Delhi, Delhi")),
        ("मेरा जन्म दिल्ली", Some("Delhi, Delhi")),
        ("born in Nawatoli, Gumla, Jharkhand", Some("Nawatoli, Gumla, Jharkhand")),
        ("born in Satna, Madhya Pradesh", Some("Satna, Madhya Pradesh")),
        // There are many of them, so the app has to ask.
        ("born in Rampur", None),
        // A name without "in" or a state can be any word.
        ("does pali say anything", None),
        ("born in Odisha", None),
    ] {
        assert_eq!(find(text).as_deref(), wanted, "{text}");
    }
    let states = places.states();
    assert_eq!(states.len(), 36);
    // India lies between these lines, so a mixed-up north and east can't pass.
    let mut count = 0;
    for state in &states {
        let towns = places.towns(state);
        let mut labels = towns.all.clone();
        labels.dedup();
        assert_eq!(labels.len(), towns.all.len(), "{state} has a name twice");
        assert!(towns.large.iter().all(|large| towns.all.contains(large)), "{state}");
        for label in &towns.all {
            let list: Vec<String> = format!("{label} {state}").to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(String::from).collect();
            let place = places.find(&list).0.unwrap();
            assert_eq!((&place.label, &place.state), (label, state));
            assert!((6 * 60..37 * 60).contains(&place.north) && (68 * 60..98 * 60).contains(&place.east), "{place:?}");
            count += 1;
        }
    }
    assert!(count > 7000);
}

#[test]
fn knows_the_villages() {
    let places = Places::starter();
    let mut count = 0;
    for state in places.states() {
        let districts = places.districts(&state);
        assert!(!districts.is_empty(), "{state}");
        for district in &districts {
            let villages = places.villages_of(&state, district);
            assert!(!villages.is_empty() && villages.is_sorted(), "{district}, {state}");
            count += villages.len();
        }
    }
    assert!(count > 450_000, "{count}");
}
