fn main() {
    let arr = [-1, 0, 1, 2, 30, 4, 500];
    let i: usize = input();

    println!("{}", arr[i]);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
