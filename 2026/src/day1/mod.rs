use itertools::Itertools;

pub const SOLUTION: common::Solution = common::Solution {
    name: "Day 1: Dusty Shed",
    input: std::include_bytes!("input"),
    solve: self::solve,
};

pub fn solve(input: &[u8]) -> (String, String) {
    let input = String::from_utf8_lossy(input);
    let input = input.as_ref();

    let numbers: Vec<u64> = input
        .lines()
        .map(|line| line.parse())
        .try_collect()
        .expect("all lines should be valid numbers.");

    let occurrences = numbers.iter().counts();

    // Part 1
    let part1: u64 = occurrences
        .iter()
        .sorted_unstable_by_key(|(_, v)| std::cmp::Reverse(*v))
        .take(3)
        .map(|(k, _)| **k)
        .product();

    // Part 2
    let part2: u64 = occurrences
        .iter()
        .sorted_unstable_by_key(|(_, v)| *v)
        .take(3)
        .map(|(k, _)| **k)
        .product();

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
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        "186276"
    );
    solution!(p1, p1_solution, "138371296");

    // Part 2
    example!(
        p2,
        p2_example_1,
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        "193050"
    );
    // solution!(p2, p2_solution, "");
}
