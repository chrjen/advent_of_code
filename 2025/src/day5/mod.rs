use common_v2::prelude::*;

pub struct Solution;

pub struct State {
    ranges: Box<[(u64, u64)]>,
    ingredients: Box<[u64]>,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 5: Cafeteria";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        let input = String::from_utf8_lossy(input);
        let (range_input, ingredient_input) = input
            .split_once("\n\n")
            .expect("should be a range and ingredient section");

        let mut ranges = Vec::new();
        let mut ingredients = Vec::new();

        for line in range_input.lines() {
            let (start, end) = line
                .split_once("-")
                .expect("range should have syntax 'start-end'");
            ranges.push((
                start.parse().expect("should be valid number"),
                end.parse().expect("should be valid number"),
            ));
        }

        for line in ingredient_input.lines() {
            ingredients.push(line.parse().expect("should be a valid number"));
        }

        Box::new(State {
            ranges: ranges.into_boxed_slice(),
            ingredients: ingredients.into_boxed_slice(),
        })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut count: u64 = 0;

        'outer: for &ingredient in &self.ingredients {
            for &(start, end) in &self.ranges {
                if ingredient > start && ingredient <= end {
                    count += 1;
                    continue 'outer;
                }
            }
        }

        count.into()
    }

    fn part2(&self) -> Output {
        let mut total: u64 = 0;

        let mut ranges = self.ranges.clone();

        ranges.sort_by_key(|(_, end)| *end);
        ranges.sort_by_key(|(start, _)| *start);

        let mut max = 0;
        for &(start, end) in ranges.iter() {
            if end + 1 <= max {
                continue;
            }

            total += end - start.max(max) + 1;

            max = max.max(end + 1);
        }

        total.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common_v2::{example, solution};

    example!(
        p1,
        p1_example_1,
        "3-5
10-14
16-20
12-18

1
5
8
11
17
32",
        3_u64
    );
    solution!(p1, p1_solution, 520_u64);

    example!(
        p2,
        p2_example_1,
        "3-5
10-14
16-20
12-18

1
5
8
11
17
32",
        14_u64
    );

    example!(
        p2,
        p2_example_2,
        "2-4
3-4
3-5
11-14
12-13
15-17
19-20
25-25

2
3
4
5
11
12
13
14
15
16
17
19
20
25",
        14_u64
    );

    example!(
        p2,
        p2_example_3,
        "2-3
5-6
1-8

1",
        8_u64
    );

    solution!(p2, p2_solution, 347338785050515_u64);
}
