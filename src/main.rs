// barehttp prototype entry point (the static server).
mod words;

fn greet(name: &str) -> String {
    format!("hello, {name}")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("--version") => println!("{} 0.1.0-proto", env!("CARGO_PKG_NAME")),
        Some("words") => {
            let text = args[2..].join(" ");
            println!("{}", words::count_words(&text));
        }
        Some(other) => println!("{}", greet(other)),
        None => println!("{}: prototype ready", env!("CARGO_PKG_NAME")),
    }
}
