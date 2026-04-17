use std::io;

fn main() {
    let mut num1: i64 = read_int();
    let mut num2: i64 = read_int();

    num1 = num1 ^ num2;
    num2 = num1 ^ num2;
    num1 = num1 ^ num2;

    println!("{}", num1);
    println!("{}", num2);
}

fn read_int() -> i64 {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("ошибка чтения");

    input.trim().parse().unwrap()
}

