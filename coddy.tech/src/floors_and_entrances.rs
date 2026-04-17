fn main() {
    ////////////////////////////////////////////////////////////////////////////////
    println!(">> \x1b[5m {:=^20} \x1b[0m <<", " started ");
    ////////////////////////////////////////////////////////////////////////////////

    let floors_per_entrance = input::<u32>();
    let appartments_per_floor = input::<u32>();
    let number = input::<u32>();
    let pos = number - 1;

    let floor = pos / appartments_per_floor;
    let entrance = floor / floors_per_entrance;
    let floor = floor - floors_per_entrance * entrance;

    println!("Квартира с номером {} находится в подъезде {} на {} этаже", 
        number, entrance + 1, floor + 1
    );
}


fn input<T: std::str::FromStr>() -> T
where T::Err: std::fmt::Debug
{
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).expect("ошибка чтения");
    buf.trim().parse().unwrap()
}
