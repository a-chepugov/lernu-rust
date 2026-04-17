fn main() {
    println!("Hello, Rust! Version 1.0");
    let mut args = std::env::args();
    let _app = args.next(); // Skip the first argument (program name)
    if let Some(name) = args.next() {
        println!("Hi, {name}!");
    } else {
        println!("Usage: app <name>");
    }

}
