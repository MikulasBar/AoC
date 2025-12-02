const INPUT: &str = include_str!("input.txt");

pub fn run() {
    let r: u64 = INPUT
        .split(',')
        .map(|r| {
            *r.split('-')
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<u64>>()
                .last_chunk::<2>()
                .unwrap()
        })
        .flat_map(|[l, h]| l..=h)
        .filter(|n| matches(*n))
        .sum();

    println!("{:?}", r);
}

fn matches(n: u64) -> bool {
    let s = n.to_string().chars().collect::<Vec<char>>();
    for i in (1..s.len() / 2 + 1).rev() {
        let mut p = s.clone();
        p.rotate_left(i);
        if s == p {
            return true;
        }
    }

    false
}
