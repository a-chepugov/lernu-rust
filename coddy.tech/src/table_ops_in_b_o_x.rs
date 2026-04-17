fn main() {
    let num1: i32 = input();
    let num2: i32 = input();

    print_ops(num1, num2);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}

fn print_ops(a: i32, b: i32) {
    println!("{:#b} + {:#b} = {:#b}", a, b, a + b);
    println!("{:#o} + {:#o} = {:#o}", a, b, a + b);
    println!("{:#x} + {:#x} = {:#x}", a, b, a + b);
    println!("");
    println!("{:#b} - {:#b} = {:#b}", a, b, a - b);
    println!("{:#o} - {:#o} = {:#o}", a, b, a - b);
    println!("{:#x} - {:#x} = {:#x}", a, b, a - b);
    println!("");
    println!("{:#b} * {:#b} = {:#b}", a, b, a * b);
    println!("{:#o} * {:#o} = {:#o}", a, b, a * b);
    println!("{:#x} * {:#x} = {:#x}", a, b, a * b);
    println!("");
    println!("{:#b} / {:#b} = {:#b}", a, b, a / b);
    println!("{:#o} / {:#o} = {:#o}", a, b, a / b);
    println!("{:#x} / {:#x} = {:#x}", a, b, a / b);
    println!("");
    println!("{:#b} % {:#b} = {:#b}", a, b, a % b);
    println!("{:#o} % {:#o} = {:#o}", a, b, a % b);
    println!("{:#x} % {:#x} = {:#x}", a, b, a % b);
}
