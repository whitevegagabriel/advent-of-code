use crate::common::test;
use itertools::Itertools;

const MODULE: &str = module_path!();

#[test]
fn p1_example() {
    test("example", MODULE, p1, 31);
}

#[test]
fn p1_input() {
    test("input", MODULE, p1, 7874);
}

#[test]
fn p2_example() {
    test("example", MODULE, p2, 16);
}

#[test]
fn p2_input() {
    test("input", MODULE, p2, 1772);
}

fn p1(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            let chars = line.chars().collect_vec();
            shortest_instruction(&chars)
        })
        .sum::<usize>()
}

fn p2(input: &str) -> usize {
    let chars = input.lines().flat_map(|line| line.chars()).collect_vec();
    shortest_instruction(&chars)
}

fn shortest_instruction(chars: &[char]) -> usize {
    (1_usize..)
        .find(|num_instructions| {
            (0_usize..*num_instructions).all(|start_idx| {
                let mut found_char = None;
                let mut followed_rules = true;
                let mut i = 0;
                while followed_rules
                    && let Some(char) =
                        chars.get(start_idx + i * num_instructions)
                {
                    i += 1;

                    if char == &'?' {
                        continue;
                    }

                    match found_char {
                        None => found_char = Some(char),
                        Some(v) if v != char => followed_rules = false,
                        _ => {}
                    }
                }
                followed_rules
            })
        })
        .expect("should find a rule that fits")
}
