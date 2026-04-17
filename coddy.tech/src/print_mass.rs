fn main() {
    let kg: f64 = input();
    let lb: f64 = input();

    println!("{:.} kg = {:.3} lbs", kg, kg * 2.205);
    println!("{:.} lbs = {:.3} kg", lb, lb * 0.454);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
