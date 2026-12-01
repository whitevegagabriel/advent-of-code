use crate::common::test;
use itertools::Itertools;

const MODULE: &str = module_path!();

#[test]
fn p1_example() {
    test("example", MODULE, p1, 186276);
}

#[test]
fn p1_input() {
    test("input", MODULE, p1, 147517440);
}

#[test]
fn p2_example() {
    test("example", MODULE, p2, 193050);
}

#[test]
fn p2_input() {
    test("input", MODULE, p2, 333520242);
}

fn p1(input: &str) -> usize {
    let nums = input.lines().map(|l| l.parse::<usize>().unwrap());
    nums.counts()
        .iter()
        .sorted_by(|(num, count), (num2, count2)| count.cmp(count2))
        .rev()
        .take(3)
        .map(|(num, count)| num)
        .product()
}

fn p2(input: &str) -> usize {
    let nums = input.lines().map(|l| l.parse::<usize>().unwrap());
    nums.counts()
        .iter()
        .sorted_by(|(num, count), (num2, count2)| count.cmp(count2))
        .take(3)
        .map(|(num, count)| num)
        .product()
}
