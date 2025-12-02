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
        .filter(|n| {
            let mut s = n.to_string();
            let l = s.len();
            if l % 2 == 1 {
                return false;
            };
            let p = s.split_off(l / 2);

            s == p
        })
        .sum();

    println!("{:?}", r);
}
