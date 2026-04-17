fn main() {
    let num: i32 = input();

    println!("{:#b}", num);
    println!("{:#o}", num);
    println!("{:#x}", num);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}

