// barehttp prototype entry point (the static server).
mod words;

fn greet(name: &str) -> String {
    format!("hello, {name}")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {