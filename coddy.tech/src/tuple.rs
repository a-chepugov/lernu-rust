fn main() {
    let safe = ('🍏','🪙','🍐','🪙','🍊','🪙','🍓','🪙','🍒','🪙');
    println!("{}, {}, {}, {}, {}", safe.0, safe.2, safe.4, safe.6, safe.8);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
