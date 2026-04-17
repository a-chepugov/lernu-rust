fn main() {
    let mut arr: [i32; 10] = [0; 10];
    let index: usize = input();
    let item: i32 = input();

    arr[index] = item;

    println!("{:?}", arr);
}

fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
