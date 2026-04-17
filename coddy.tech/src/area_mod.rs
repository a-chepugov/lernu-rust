use std::io;

fn main() {
    let area_all: i64 = read_int();
    let area_item: i64 = read_int();

    println!("На поле доступно еще {} кв.м свободного места", area_all % area_item);
}

fn read_int() -> i64 {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("ошибка чтения");

    input.trim().parse().unwrap()
}

