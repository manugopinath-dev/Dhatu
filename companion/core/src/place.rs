//! The towns of India, on the phone, so that nobody's place of birth has to go to a map service.
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::spelling::words;

/// The app has to show it.
pub const CREDIT: &str = "Towns of India: GeoNames (geonames.org), under CC BY 4.0 (creativecommons.org/licenses/by/4.0). Shortened, and the places are rounded.";
/// Older names of states that people still write.
const STATES: [(&str, &str); 4] = [("orissa", "odisha"), ("pondicherry", "puducherry"), ("uttaranchal", "uttarakhand"), ("tamilnadu", "tamil nadu")];

/// In minutes of a circle north of the equator and east of Greenwich.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub name: String,
    /// The name, and the district if the state has that name more than once.
    pub label: String,
    pub state: String,
    pub north: i64,
    pub east: i64,
}

/// A large city, with its names in several languages.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct City {
    name: String,
    words: Vec<String>,
    north: i64,
    east: i64,
}

/// The towns of a state to choose from, first the large ones.
#[derive(Debug, Serialize)]
pub struct Towns {
    pub large: Vec<String>,
    pub all: Vec<String>,
}

pub struct Places {
    towns: Vec<Place>,
    /// The words of the label and of the state, for each town.
    full: Vec<Vec<String>>,
    /// Names that only one town of India has.
    only: HashMap<Vec<String>, usize>,
    cities: Vec<(Vec<String>, Place)>,
}

impl Places {
    pub fn starter() -> Self {
        let towns: Vec<Place> = include_str!("../../towns.tsv").lines().filter(|line| !line.starts_with('#')).map(|line| read(line).expect("a test checks the towns in the app")).collect();
        let full = towns.iter().map(|town| [words(&town.label), words(&town.state)].concat()).collect();
        let mut count: HashMap<Vec<String>, Vec<usize>> = HashMap::new();
        for (at, town) in towns.iter().enumerate() {
            count.entry(words(&town.name)).or_default().push(at);
        }
        let only = count.into_iter().filter(|(_, all)| all.len() == 1).map(|(name, all)| (name, all[0])).collect();
        let cities: Vec<City> = serde_json::from_str(include_str!("../../places.json")).expect("a test checks the places in the app");
        let cities = cities.into_iter().map(|city| {
            let far = |town: &&Place| (town.north - city.north).abs() + (town.east - city.east).abs();
            let town = towns.iter().filter(|town| town.name == city.name).min_by_key(far).expect("a test checks the places in the app");
            (city.words, town.clone())
        }).collect();
        Self { towns, full, only, cities }
    }

    pub fn states(&self) -> Vec<String> {
        let mut states: Vec<String> = self.towns.iter().map(|town| town.state.clone()).collect();
        states.sort();
        states.dedup();
        states
    }

    pub fn towns(&self, state: &str) -> Towns {
        let mut large: Vec<String> = self.cities.iter().filter(|(_, city)| city.state == state).map(|(_, city)| city.label.clone()).collect();
        large.sort();
        Towns { large, all: self.towns.iter().filter(|town| town.state == state).map(|town| town.label.clone()).collect() }
    }

    /// The place in a sentence, and the other words. A town needs its state, as in "Baripada, Odisha", or a word such as "in"
    /// and a name that no other town has. So "Rampur" alone is nowhere, because there are many.
    pub fn find(&self, list: &[String]) -> (Option<&Place>, Vec<String>) {
        let list: Vec<String> = list.iter().flat_map(|word| STATES.iter().find(|(old, _)| old == word).map_or_else(|| vec![word.clone()], |(_, new)| words(new))).collect();
        let position = |name: &[String]| list.windows(name.len().max(1)).position(|part| part == name);
        let named = self.full.iter().enumerate().filter_map(|(at, full)| Some((at, position(full)?, full.len()))).max_by_key(|(_, _, size)| *size);
        if let Some((at, start, size)) = named {
            return (Some(&self.towns[at]), [&list[..start], &list[start + size..]].concat());
        }
        if let Some((_, city)) = self.cities.iter().find(|(names, _)| names.iter().any(|name| list.contains(name))) {
            return (Some(city), list);
        }
        for size in (1..=4).rev() {
            for (start, name) in list.windows(size).enumerate().skip(1) {
                let is_place = ["in", "at", "from", "near"].contains(&list[start - 1].as_str()) && name.iter().map(String::len).sum::<usize>() > 3;
                if let Some(at) = self.only.get(name).filter(|_| is_place) {
                    return (Some(&self.towns[*at]), [&list[..start], &list[start + size..]].concat());
                }
            }
        }
        (None, list)
    }
}

/// The state, the name, the district or nothing, and the two numbers.
fn read(line: &str) -> Option<Place> {
    let parts: Vec<&str> = line.split('\t').collect();
    let [state, name, district, north, east] = parts[..] else { return None };
    let label = if district.is_empty() { name.to_string() } else { format!("{name}, {district}") };
    Some(Place { name: name.into(), label, state: state.into(), north: north.parse().ok()?, east: east.parse().ok()? })
}
