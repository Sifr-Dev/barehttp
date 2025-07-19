// barehttp prototype entry point (the static server).
mod words;

fn greet(name: &str) -> String {
    format!("hello, {name}")
}

fn main() {