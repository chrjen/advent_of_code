use std::collections::HashSet;

use fxhash::FxHashSet;
use itertools::Itertools;

pub const SOLUTION: common::Solution = common::Solution {
    name: "Day 3: Foggy Forest",
    input: std::include_bytes!("input"),
    solve: self::solve,
};

pub fn solve(input: &[u8]) -> (String, String) {
    let input = String::from_utf8_lossy(input);
    let input = input.as_ref();

    let trees: FxHashSet<(i32, i32)> = {
        let mut set: FxHashSet<(i32, i32)> = HashSet::default();

        for (y, line) in (1..).zip(input.lines()) {
            for (x, c) in (1..).zip(line.chars()) {
                if c == '#' {
                    set.insert((x, y));
                }
            }
        }

        set
    };

    // Part 1
    let mut part1 = 0;
    for [p0, p1] in trees.iter().array_combinations() {
        if (p0.0 > p1.0 && p0.1 > p1.1) || (p0.0 < p1.0 && p0.1 < p1.1) {
            continue;
        }

        let sx = p0.0.abs_diff(p1.0);
        let sy = p0.1.abs_diff(p1.1);
        if sx != sy || sx == 0 || sy == 0 {
            continue;
        }

        if trees.contains(&(p0.0, p1.1)) && trees.contains(&(p1.0, p0.1)) {
            part1 += 1;
        }
    }

    // Part 2
    let mut part2 = 0;
    for [mut p0, mut p1] in trees.iter().array_combinations() {
        if p0.0 > p1.0 || p1.1 > p0.1 {
            (p0, p1) = (p1, p0);
        }

        if p0.0 > p1.0 || p1.1 > p0.1 {
            continue;
        }

        let sx = p1.0 - p0.0;
        let sy = p1.1 - p0.1;

        if sx == 0 || (sx - sy) % 2 != 0 {
            continue;
        }

        let ds = (sx - sy) / 2;

        if trees.contains(&(p0.0 + ds, p1.1 + ds)) && trees.contains(&(p1.0 - ds, p0.1 - ds)) {
            part2 += 1;
        }
    }

    (part1.to_string(), part2.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{example, solution};

    // Part 1
    example!(
        p1,
        p1_example_1,
        "#...#
.....
.....
.....
#...#",
        "1"
    );
    example!(
        p1,
        p1_example_2,
        ".#..#
.....
.....
.#..#
.....",
        "1"
    );
    example!(
        p1,
        p1_example_3,
        ".....
.....
.##..
.##..
.....",
        "1"
    );
    example!(
        p1,
        p1_example_4,
        "#.###
.##.#
##.##
.#.#.
.##.#
",
        "1"
    );
    example!(
        p1,
        p1_example_5,
        "#..#
.##.
.##.
#..#",
        "2"
    );
    example!(
        p1,
        p1_example_6,
        "#...#
.....
..#.#
.....
#.#.#",
        "2"
    );
    example!(
        p1,
        p1_example_7,
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        "2"
    );
    example!(
        p1,
        p1_example_8,
        ".##..
.##.#
.....
#.##.
..##.",
        "2"
    );
    example!(
        p1,
        p1_example_9,
        "#.#.#
.....
#.#.#
.....
#.#.#",
        "5"
    );
    example!(
        p1,
        p1_example_10,
        "#####
#####
#####
#####
#####",
        "30"
    );
    solution!(p1, p1_solution, "427");

    // Part 2

    example!(
        p2,
        p2_example_1,
        "#...#
.....
.....
.....
#...#",
        "1"
    );
    example!(
        p2,
        p2_example_2,
        ".#...
....#
.....
#....
...#.",
        "1"
    );
    example!(
        p2,
        p2_example_3,
        "..#..
.....
#...#
.....
..#..",
        "1"
    );
    example!(
        p2,
        p2_example_4,
        "....#..
.......
#......
.......
......#
.......
..#....",
        "1"
    );
    example!(
        p2,
        p2_example_5,
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "6"
    );
    example!(
        p2,
        p2_example_6,
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "6"
    );
    example!(
        p2,
        p2_example_7,
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "5"
    );
    example!(
        p2,
        p2_example_8,
        "#######
#######
#######
#######
#######
#######
#######",
        "196"
    );
    solution!(p2, p2_solution, "2675");
}
