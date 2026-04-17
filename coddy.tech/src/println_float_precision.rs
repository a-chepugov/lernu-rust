fn main() {
    let num: f64 = input();
    let prec: usize = input();

    println!("{:1$}", num, prec);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}

