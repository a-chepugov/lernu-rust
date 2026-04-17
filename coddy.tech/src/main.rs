const PI: f64 = 3.141592653589793;

fn

fn main() {
    ////////////////////////////////////////////////////////////////////////////////
    println!(">> \x1b[5m {:=^20} \x1b[0m <<", " started ");
    ////////////////////////////////////////////////////////////////////////////////

    let n: u32 = input();
    let x: f64 = input();
    let res = 4. * PI * r * r * r / 3.;
    println!("{:.3}", res);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
