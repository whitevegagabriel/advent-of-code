use crate::common::test;
use itertools::Itertools;

const MODULE: &str = module_path!();

#[test]
fn p1_example() {
    test("example", MODULE, p1, 23);
}

#[test]
fn p1_input() {
    test("input", MODULE, p1, 3960);
}

#[test]
fn p2_example() {
    test("example", MODULE, p2, 103);
}

#[test]
fn p2_input() {
    test("input", MODULE, p2, 6445);
}

fn p1(input: &str) -> usize {
    let first = input.chars().next().map(map_to_num).unwrap();
    let first_distance = compute_distance((6, first));
    let total_distance = input
        .chars()
        .map(map_to_num)
        .tuple_windows()
        .map(compute_distance)
        .sum::<isize>()
        + first_distance;
    total_distance as usize
}

fn p2(input: &str) -> usize {
    let mut nums = input.chars().map(map_to_num).sorted().rev().peekable();
    let first = nums.peek().unwrap();
    let first_distance = compute_distance((6, *first));
    let total_distance =
        nums.tuple_windows().map(compute_distance).sum::<isize>()
            + first_distance;
    total_distance as usize
}

fn compute_distance(pair: (isize, isize)) -> isize {
    let diff = pair.1 - pair.0;
    if diff < 0 {
        diff + 6
    } else if diff == 0 {
        6
    } else {
        diff
    }
}

fn map_to_num(c: char) -> isize {
    match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("should only have one in roygbv"),
    }
}
