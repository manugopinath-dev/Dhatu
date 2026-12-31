//! Shows how questions are understood, one on each line of the input.
fn main() {
    for line in std::io::stdin().lines().map_while(Result::ok) {
        println!("{}", serde_json::to_string(&companion_core::understand(&line)).unwrap());
    }
}
