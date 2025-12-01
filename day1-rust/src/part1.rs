const INPUT: &str = include_str!("input.txt");

pub fn run() {
    let r = INPUT
        .replace("L", "-")
        .replace("R", "+")
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .fold((0, 50), |(c, n), x| {
            let n = (n + x + 100) % 100;
            let c = c + if n == 0 { 1 } else { 0 };
            (c, n)
        });

    println!("{}", r.0)
}
