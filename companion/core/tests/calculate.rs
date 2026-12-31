use companion_core::{Calculations, Date, Subject};

const FILE: &str = include_str!("../../calculations/suryasiddhanta.json");

fn answer(tool: &str, date: Date) -> String {
    let all = &Calculations::starter()[0];
    all.work(all.tools.iter().find(|one| one.name == tool).unwrap(), date).unwrap().answer
}

#[test]
fn reads_what_comes_with_the_app() {
    assert!(Subject::starter().iter().any(|subject| subject.has("ramayana-ba.dhatu") && !subject.has("ramayanasomething.dhatu")));
    assert_eq!(Calculations::starter().len(), 1);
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
    assert!(Calculations::read(&" ".repeat(70_000)).is_err());
}
