// barehttp prototype entry point (the static server).
fn greet(name: &str) -> String {
    format!("hello, {name}")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "--version" {
        println!("{} 0.1.0-proto", env!("CARGO_PKG_NAME"));
    } else if args.len() > 1 {
        println!("{}", greet(&args[1]));
    } else {
        println!("{}: prototype ready", env!("CARGO_PKG_NAME"));
    }
}
