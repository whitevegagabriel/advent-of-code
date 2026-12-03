use crate::common::{Point2, parse_to_set, test};
use itertools::Itertools;

const MODULE: &str = module_path!();

#[test]
fn p1_example() {
    test("example", MODULE, p1, 91);
}

#[test]
fn p1_input() {
    test("input", MODULE, p1, 402);
}

#[test]
fn p2_example() {
    test("example", MODULE, p2, 196);
}

#[test]
fn p2_input() {
    test("input", MODULE, p2, 1929);
}

fn p1(input: &str) -> usize {
    let points = parse_to_set::<isize>(input, &'#');
    points
        .iter()
        .tuple_combinations()
        .filter(|(point1, point2)| {
            if point1.x == point2.x
                || point1.y == point2.y
                || point1.x - point2.x != point1.y - point2.y
            {
                return false;
            }

            let point3 = Point2 {
                x: point1.x,
                y: point2.y,
            };
            let point4 = Point2 {
                x: point2.x,
                y: point1.y,
            };
            points.contains(&point3) && points.contains(&point4)
        })
        .count()
}

fn p2(input: &str) -> usize {
    let points = parse_to_set::<isize>(input, &'#');
    points
        .iter()
        .tuple_combinations()
        .map(|(point1, point2)| {
            if point1.x == point2.x
                || point1.y == point2.y
                || (point1.x < point2.x) != (point1.y < point2.y)
            {
                return 0;
            }

            let point3 = Point2 {
                x: point1.x,
                y: point2.y,
            };
            let point4 = Point2 {
                x: point2.x,
                y: point1.y,
            };
            let found_square = if point1.x - point2.x == point1.y - point2.y
                && points.contains(&point3)
                && points.contains(&point4)
            {
                1
            } else {
                0
            };

            let horz_dist = point1.x.abs_diff(point2.x) as isize;
            let vert_dist = point1.y.abs_diff(point2.y) as isize;
            let point3 = Point2 {
                x: point1.x - vert_dist,
                y: point1.y + horz_dist,
            };
            let point4 = Point2 {
                x: point2.x - vert_dist,
                y: point2.y + horz_dist,
            };

            let found_rotated =
                if points.contains(&point3) && points.contains(&point4) {
                    1
                } else {
                    0
                };

            found_square + found_rotated
        })
        .sum()
}
