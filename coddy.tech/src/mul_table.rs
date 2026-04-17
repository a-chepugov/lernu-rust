use std::io;

fn main() {
    let num1: i64 = read_int();
    let num2: i64 = read_int();

    print_muls(num1);
    println!();
    print_muls(num2);
}

fn read_int() -> i64 {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("ошибка чтения");

    input.trim().parse().unwrap()
}

fn print_muls(a: i64) {
    print_mul(a, 1);
    print_mul(a, 2);
    print_mul(a, 3);
    print_mul(a, 4);
    print_mul(a, 5);
    print_mul(a, 6);
    print_mul(a, 7);
    print_mul(a, 8);
    print_mul(a, 9);
    print_mul(a, 10);
}

fn print_mul(a: i64, b: i64) {
    println!("{} x {} = {}", a, b, a * b);
}
