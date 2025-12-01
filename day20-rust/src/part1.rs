use std::collections::HashSet;

use crate::point::Point;


const INPUT: &str = include_str!("./input.txt");
const SIZE: usize = 141;

pub fn run() {
    let (mut grid, start, end) = parse_input(INPUT);
    mark_grid(&mut grid, start, end);
    let res = find_good_cheats(&grid, start, end);

}

fn find_good_cheats(grid: &Vec<Vec<Node>>, start: Point, end: Point) -> usize {
    let mut cheats = HashSet::new();



    cheats.len()
}

fn cheats_in_pos(point: Point, grid: &Vec<Vec<Node>>, cheats: &mut HashSet<(Point, Point)>) {
    
}

fn mark_grid(grid: &mut Vec<Vec<Node>>, start: Point, end: Point) {
    let mut mark = 0;
    let mut curr = end;

    while curr != start {
        curr.set(grid, Node::N(mark));
        mark += 1;

        for dir in [(-1, 0), (1, 0), (0, -1), (0, 1)].iter() {
            let new = curr.add_dir(*dir);

            if let Node::N(0) = new.get(grid) {
                curr = new;
            }
        }
    }

    start.set(grid, Node::N(mark));
}

fn parse_input(input: &str) -> (Vec<Vec<Node>>, Point, Point) {
    let mut start = Point::new(0, 0);
    let mut end = Point::new(0, 0);
    let grid = input.lines()
        .enumerate()
        .map(|(i, l)| l.chars()
            .enumerate()
            .map(|(j, ch)| match ch {
                '.' => Node::N(0),
                '#' => Node::Wall,
                'S' => {
                    start = Point::new(i as i32, j as i32);
                    Node::N(0)
                },
                'E' => {
                    end = Point::new(i as i32, j as i32);
                    Node::N(0)
                },
                _ => unreachable!(),
            })
            .collect()
        )
        .collect();

    (grid, start, end)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Node {
    N(usize),
    Wall,
}