//! The towns of India, on the phone, so that nobody's place of birth has to go to a map service.
use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::spelling::words;

/// The app has to show it.
pub const CREDIT: &str = "Towns and villages of India: GeoNames (geonames.org), under CC BY 4.0 (creativecommons.org/licenses/by/4.0). Shortened, and the places are rounded.";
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
    villages: OnceLock<Villages>,
}

/// Almost half a million names. They are unpacked when someone first needs one.
struct Villages {
    text: String,
    districts: Vec<District>,
}

struct District {
    state: String,
    name: String,
    /// The words of the district and of the state.
    full: Vec<String>,
    lines: Range<usize>,
}

impl Villages {
    fn unpack() -> Self {
        let bytes = miniz_oxide::inflate::decompress_to_vec(include_bytes!("../../villages.deflate")).expect("a test checks the villages in the app");
        let text = String::from_utf8(bytes).expect("a test checks the villages in the app");
        let mut districts: Vec<District> = Vec::new();
        let mut at = 0;
        for line in text.split_inclusive('\n') {
            let end = at + line.len();
            if let Some((state, name)) = line.strip_prefix('=').and_then(|area| area.trim_end().split_once('\t')) {
                districts.push(District { state: state.into(), name: name.into(), full: [words(name), words(state)].concat(), lines: end..end });
            } else if let Some(district) = districts.last_mut() {
                district.lines.end = end;
            }
            at = end;
        }
        Self { text, districts }
    }

    fn of<'a>(&'a self, district: &'a District) -> impl Iterator<Item = Place> + 'a {
        self.text[district.lines.clone()].lines().filter_map(|line| {
            let mut parts = line.split('\t');
            let (name, north, east) = (parts.next()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            Some(Place { name: name.into(), label: format!("{name}, {}", district.name), state: district.state.clone(), north, east })
        })
    }

    /// "Nawatoli, Gumla, Jharkhand": where it starts, how many words it has, and the village. The longest name wins.
    fn find(&self, list: &[String]) -> Option<(usize, usize, Place)> {
        let found = self.districts.iter().filter_map(|district| Some((list.windows(district.full.len()).position(|part| part == district.full)?, district)));
        found.filter_map(|(at, district)| {
            let last = list[..at].last()?;
            // Reading every name into words takes long, so first only the ones with the right last word.
            let names = self.of(district).filter(|place| place.name.to_lowercase().trim_end_matches(|c: char| !c.is_alphanumeric()).ends_with(last.as_str()));
            names.filter_map(|place| { let name = words(&place.name); list[..at].ends_with(&name).then(|| (at - name.len(), name.len() + district.full.len(), place)) }).max_by_key(|(_, size, _)| *size)
        }).max_by_key(|(_, size, _)| *size)
    }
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
        Self { towns, full, only, cities, villages: OnceLock::new() }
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

    fn villages(&self) -> &Villages {
        self.villages.get_or_init(Villages::unpack)
    }

    pub fn districts(&self, state: &str) -> Vec<String> {
        self.villages().districts.iter().filter(|district| district.state == state).map(|district| district.name.clone()).collect()
    }

    /// The names of the villages, which `find` knows with their district and state.
    pub fn villages_of(&self, state: &str, name: &str) -> Vec<String> {
        let all = self.villages();
        all.districts.iter().filter(|district| district.state == state && district.name == name).flat_map(|district| all.of(district)).map(|place| place.name).collect()
    }

    /// The place in a sentence, and the other words. A town needs its state, as in "Baripada, Odisha", or a word such as "in"
    /// and a name that no other town has. So "Rampur" alone is nowhere, because there are many.
    /// A village needs its district and its state.
    pub fn find(&self, list: &[String]) -> (Option<Place>, Vec<String>) {
        let list: Vec<String> = list.iter().flat_map(|word| STATES.iter().find(|(old, _)| old == word).map_or_else(|| vec![word.clone()], |(_, new)| words(new))).collect();
        let position = |name: &[String]| list.windows(name.len().max(1)).position(|part| part == name);
        let named = self.full.iter().enumerate().filter_map(|(at, full)| Some((at, position(full)?, full.len()))).max_by_key(|(_, _, size)| *size);
        // Without the name of a state there is no village, and nothing to unpack.
        if self.towns.chunk_by(|a, b| a.state == b.state).any(|towns| position(&words(&towns[0].state)).is_some()) {
            // "Rampur, Satna, Madhya Pradesh" is longer than the town "Satna, Madhya Pradesh".
            if let Some((start, size, village)) = self.villages().find(&list).filter(|(_, size, _)| named.is_none_or(|(_, _, town)| *size > town)) {
                return (Some(village), [&list[..start], &list[start + size..]].concat());
            }
        }
        if let Some((at, start, size)) = named {
            return (Some(self.towns[at].clone()), [&list[..start], &list[start + size..]].concat());
        }
        if let Some((_, city)) = self.cities.iter().find(|(names, _)| names.iter().any(|name| list.contains(name))) {
            return (Some(city.clone()), list);
        }
        for size in (1..=4).rev() {
            for (start, name) in list.windows(size).enumerate().skip(1) {
                let is_place = ["in", "at", "from", "near"].contains(&list[start - 1].as_str()) && name.iter().map(String::len).sum::<usize>() > 3;
                if let Some(at) = self.only.get(name).filter(|_| is_place) {
                    return (Some(self.towns[*at].clone()), [&list[..start], &list[start + size..]].concat());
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
