#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    println!("Hello, Rust! Version 1.0");

    let x = 42;
    println!("x = {0:b}, {0:o}, {0:x}, {0:X}, {0:>8}", x);
    println!("{0:>8}", x);
    println!("{0:<8}", x);
    println!("{0:^8}", x);
    println!("{0:08.2}", x);
    println!(": = {:?}", (x, 1));

    println!("{:?}", Point { x: 3, y: 4 });
    println!("{:#?}", Point { x: 3, y: 4 });
}
