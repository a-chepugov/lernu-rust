fn main() {
    let tup = (3, 0.1, 0.04, 0.001, 0.0005, 0.00009, 0.000002, 0.0000006);
    let (a, b, c, d, e, f, g, h) = tup;

    println!("{:.}", a as f64 + b + c + d + e + f + g + h);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
