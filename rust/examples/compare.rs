//! Runs the Rust for `test/rust.test.ts`. It reads JSON jobs, one on each line, and answers each with one line.
use std::io::{stdin, BufRead};

use dhatu::{decide, learn, unpack_skill, Examples, LearnOptions, Tool};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Job {
    packed: Option<String>,
    #[serde(default)]
    tools: Vec<Tool>,
    #[serde(default)]
    examples: Examples,
    max_features: Option<usize>,
    max_weight: Option<i32>,
    sentences: Vec<String>,
}

fn main() {
    for line in stdin().lock().lines() {
        let job: Job = serde_json::from_str(&line.unwrap()).unwrap();
        let skill = match &job.packed {
            Some(packed) => unpack_skill(packed).unwrap(),
            None => learn(job.tools, &job.examples, LearnOptions { max_features: job.max_features, max_weight: job.max_weight, ..LearnOptions::default() }),
        };
        let start = std::time::Instant::now();
        let decisions: Vec<_> = job.sentences.iter().map(|text| decide(&skill, text)).collect();
        eprintln!("{} sentences, {} µs each", decisions.len(), start.elapsed().as_micros() / decisions.len().max(1) as u128);
        println!("{}", serde_json::json!({ "sureFrom": skill.sure_from, "decisions": decisions }));
    }
}
