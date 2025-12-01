const INPUT: &str = include_str!("input.txt");

pub fn run() {
    let r = INPUT
        .replace("L", "-")
        .replace("R", "+")
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .fold((0, 50), |(c, n), x| {
            let k = (0..x)
                .chain(x + 1..=0)
                .filter(|y| (y + n) % 100 == 0)
                .count();

            (c + k, (n + x) % 100)
        });

    println!("{}", r.0);
}
