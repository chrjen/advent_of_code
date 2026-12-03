use itertools::Itertools;

pub const SOLUTION: common::Solution = common::Solution {
    name: "Day 2: Fulminating Farmland",
    input: std::include_bytes!("input"),
    solve: self::solve,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            c => Err(format!("{c} is not a valid character")),
        }
    }
}

impl Waypoint {
    const fn order(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    const fn distance(&self, other: &Self) -> usize {
        if other.order() > self.order() {
            other.order() - self.order()
        } else if other.order() == self.order() {
            6
        } else {
            6 + other.order() - self.order()
        }
    }

    fn run(initial: Waypoint, program: &[Waypoint]) -> usize {
        let mut total_distance = 0;
        let mut current_waypoint = initial;

        for next_waypoint in program.iter().copied() {
            total_distance += current_waypoint.distance(&next_waypoint);
            current_waypoint = next_waypoint;
        }

        total_distance
    }
}

pub fn solve(input: &[u8]) -> (String, String) {
    let input = String::from_utf8_lossy(input);
    let input = input.as_ref();

    let program: Box<[Waypoint]> = input
        .lines()
        .flat_map(|line| line.chars())
        .flat_map(|c| c.try_into())
        .collect();

    // Part 1
    let part1 = Waypoint::run(Waypoint::Red, &program);

    // Part 2
    let rearranged_program: Box<[Waypoint]> = program
        .iter()
        .copied()
        .sorted_unstable_by_key(|w| match w {
            Waypoint::Red => 0,
            _ => 6 - w.order(),
        })
        .collect();
    let part2 = Waypoint::run(Waypoint::Red, &rearranged_program);

    (part1.to_string(), part2.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{example, solution};

    // Part 1
    example!(p1, p1_example_1, "obbvb", "16");
    example!(p1, p1_example_2, "roygbv", "11");
    example!(p1, p1_example_3, "vbgyor", "30");
    example!(p1, p1_example_4, "vvvvvv", "35");
    solution!(p1, p1_solution, "3773");

    // Part 2
    example!(p2, p2_example_1, "rybryb", "32");
    example!(p2, p2_example_2, "vrvbvg", "33");
    example!(p2, p2_example_3, "groovyyoyo", "55");
    example!(p2, p2_example_4, "roygbvroygbvroygbv", "103");
    solution!(p2, p2_solution, "6151");
}
