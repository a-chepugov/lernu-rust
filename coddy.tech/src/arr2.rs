fn main() {
    let arr: [f64; 5];
    arr = [
        input(),
        input(),
        input(),
        input(),
        input(),
    ];

    println!("{}, {}, {}, {}, {}",
        arr[arr[0] as usize],
        arr[arr[1] as usize],
        arr[arr[2] as usize],
        arr[arr[3] as usize],
        arr[arr[4] as usize],
    );
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
