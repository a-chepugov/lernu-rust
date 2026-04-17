use std::io;

fn main() {
    let num1: i64 = read_int();
    let num2: i64 = read_int();

    print_ops(num1, num2);
}

fn read_int() -> i64 {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("ошибка чтения");

    input.trim().parse().unwrap()
}

fn print_ops(a: i64, b: i64) {
    println!("{} + ({}) = {}", a, b, a + b);
    println!("{} - ({}) = {}", a, b, a - b);
    println!("{} * ({}) = {}", a, b, a * b);
    println!("{} / ({}) = {}", a, b, a / b);
    println!("{} % ({}) = {}", a, b, a % b);
}
