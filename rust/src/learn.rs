use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use serde::Deserialize;

use crate::skill::{Skill, Tool};
use crate::text::features;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Examples {
    /// Requests for each tool, by its name.
    pub tools: HashMap<String, Vec<String>>,
    /// Requests that no tool should take.
    #[serde(default)]
    pub other: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct LearnOptions {
    /// Keep only this many features, for a smaller skill.
    pub max_features: Option<usize>,
    /// Squeeze the numbers into -max_weight to max_weight.
    pub max_weight: Option<i32>,
    /// Of 100 requests that Dhatu answers without asking, how many should be right.
    pub target: usize,
}
impl Default for LearnOptions {
    fn default() -> Self {
        Self { max_features: None, max_weight: None, target: 97 }
    }
}

type Weights = IndexMap<String, Vec<i32>>;
#[derive(Clone)]
struct Sample {
    features: Vec<String>,
    label: usize,
}

const ROUNDS: usize = 6;

/// Learns from examples with an averaged perceptron. It only adds and subtracts whole numbers.
pub fn learn(tools: Vec<Tool>, examples: &Examples, options: LearnOptions) -> Skill {
    let sample = |label| move |text: &String| Sample { features: features(text), label };
    let mut samples: Vec<Sample> = Vec::new();
    for (label, tool) in tools.iter().enumerate() {
        samples.extend(examples.tools.get(&tool.name).into_iter().flatten().map(sample(label)));
    }
    samples.extend(examples.other.iter().map(sample(tools.len())));
    let size = tools.len() + 1;
    let sure_from = find_sure_from(&samples, size, options);
    Skill { weights: fit(&samples, size, options).into_iter().collect(), tools, sure_from }
}

fn fit(samples: &[Sample], size: usize, options: LearnOptions) -> Weights {
    let mut weights = train(samples, size);
    if let Some(max) = options.max_features.filter(|&max| max > 0 && weights.len() > max) {
        let spread = |row: &[i32]| i64::from(*row.iter().max().unwrap()) - i64::from(*row.iter().min().unwrap());
        let mut rows: Vec<_> = weights.iter().map(|(feature, row)| (feature, spread(row))).collect();
        rows.sort_by_key(|&(_, spread)| std::cmp::Reverse(spread));
        let kept: HashSet<&String> = rows.into_iter().take(max).map(|(feature, _)| feature).collect();
        // The kept features have to do the work of the others, so they learn again.
        let fewer: Vec<Sample> = samples.iter().map(|s| Sample { label: s.label, features: s.features.iter().filter(|f| kept.contains(f)).cloned().collect() }).collect();
        weights = train(&fewer, size);
    }
    match options.max_weight.filter(|&max| max > 0) {
        Some(max) => squeeze(weights, max),
        None => weights,
    }
}

fn train(samples: &[Sample], size: usize) -> Weights {
    let mut now: Weights = IndexMap::new();
    for feature in samples.iter().flat_map(|sample| &sample.features) {
        if !now.contains_key(feature) {
            now.insert(feature.clone(), vec![0; size]);
        }
    }
    let mut sums = now.clone();
    let steps = ROUNDS * samples.len();
    // Keeps the sums of large sets inside 32 bits.
    let shift = (32 - (steps as u32).leading_zeros()).saturating_sub(10);
    let order = shuffled(samples);
    let mut step = 0;
    for round in 0..ROUNDS {
        for i in 0..order.len() {
            let Sample { features, label } = &order[if round % 2 == 1 { order.len() - 1 - i } else { i }];
            let scores = score(|feature| now.get(feature), features, size);
            let rival = best(&scores, Some(*label));
            // Learns from mistakes, and from answers that were right by too little.
            if i64::from(scores[*label]) - i64::from(scores[rival]) < features.len() as i64 {
                let weight = ((steps - step) >> shift) as i32;
                for feature in features {
                    let row = &mut now[feature.as_str()];
                    row[*label] += 1;
                    row[rival] -= 1;
                    let sum = &mut sums[feature.as_str()];
                    sum[*label] = sum[*label].wrapping_add(weight);
                    sum[rival] = sum[rival].wrapping_sub(weight);
                }
            }
            step += 1;
        }
    }
    sums
}

fn squeeze(mut weights: Weights, max: i32) -> Weights {
    let largest = weights.values().flatten().map(|value| i64::from(*value).abs()).max().unwrap_or(1).max(1);
    // Few numbers are close to the largest, so those are cut off to leave room for the others.
    // The nearest whole number, with halves going up, without floating points.
    let limit = |value: i32| (i64::from(value) * i64::from(max) * 4 + largest).div_euclid(2 * largest).clamp(-i64::from(max), i64::from(max)) as i32;
    weights.values_mut().flatten().for_each(|value| *value = limit(*value));
    weights.retain(|_, row| row.iter().any(|&value| value != 0));
    weights
}

/// Tests on examples it did not learn from, and finds the lead from which enough answers are right.
fn find_sure_from(samples: &[Sample], size: usize, options: LearnOptions) -> i64 {
    let folds = if samples.len() > 3000 { 1 } else { 5 };
    let mixed = shuffled(samples);
    let mut results: Vec<(i64, bool)> = Vec::new();
    for fold in 0..folds {
        let rest: Vec<Sample> = mixed.iter().enumerate().filter(|(i, _)| i % 5 != fold).map(|(_, sample)| sample.clone()).collect();
        let weights = fit(&rest, size, options);
        for Sample { features, label } in mixed.iter().skip(fold).step_by(5) {
            let (guess, lead) = rank(|feature| weights.get(feature), features, size);
            results.push((lead, guess == *label));
        }
    }
    results.sort_by_key(|&(lead, _)| std::cmp::Reverse(lead));
    let mut right = 0;
    let mut sure_from = results.first().map_or(0, |&(lead, _)| lead) + 1;
    for (i, &(lead, is_right)) in results.iter().enumerate() {
        right += usize::from(is_right);
        if right * 100 >= options.target * (i + 1) && results.get(i + 1).map(|next| next.0) != Some(lead) {
            sure_from = lead;
        }
    }
    sure_from.max(1)
}

/// The best label, and how far it is ahead of the next one, per feature and in hundredths.
pub fn rank<'a>(row: impl Fn(&str) -> Option<&'a Vec<i32>>, features: &[String], size: usize) -> (usize, i64) {
    let scores = score(row, features, size);
    let label = best(&scores, None);
    let lead = scores.get(best(&scores, Some(label))).map_or(0, |&next| i64::from(scores[label]) - i64::from(next));
    (label, lead * 100 / features.len().max(1) as i64)
}

fn score<'a>(row: impl Fn(&str) -> Option<&'a Vec<i32>>, features: &[String], size: usize) -> Vec<i32> {
    let mut scores = vec![0i32; size];
    for row in features.iter().filter_map(|feature| row(feature)) {
        for (sum, value) in scores.iter_mut().zip(row) {
            *sum = sum.wrapping_add(*value);
        }
    }
    scores
}

fn best(scores: &[i32], except: Option<usize>) -> usize {
    let mut top = usize::from(except == Some(0));
    for i in top + 1..scores.len() {
        if Some(i) != except && scores[i] > scores[top] {
            top = i;
        }
    }
    top
}

/// Always the same order for the same list.
fn shuffled<T: Clone>(list: &[T]) -> Vec<T> {
    let mut out = list.to_vec();
    let mut seed: i32 = 7;
    for i in (1..out.len()).rev() {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
        out.swap(i, seed as usize % (i + 1));
    }
    out
}
