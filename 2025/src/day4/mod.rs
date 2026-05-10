use common_v2::prelude::*;
use fxhash::FxHashSet;

pub struct Solution;

pub struct State {
    locations: FxHashSet<(i32, i32)>,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 4: Printing Department";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        let input = String::from_utf8_lossy(input);
        let mut locations: FxHashSet<_> = FxHashSet::default();
        for (y, line) in input.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                match c {
                    '@' => {
                        locations.insert((
                            x.try_into().expect("grid not too big"),
                            y.try_into().expect("grid not too big"),
                        ));
                    }
                    '.' => {} // Do nothing
                    _ => panic!(
                        "found unknown character {}. Line {}, pos {}",
                        c,
                        y + 1,
                        x + 1
                    ),
                }
            }
        }

        Box::new(State { locations })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut count: u64 = 0;
        let neighbours = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        for &(x, y) in &self.locations {
            let neighbour_count: u32 = neighbours
                .into_iter()
                .map(|(dx, dy)| self.locations.contains(&(x + dx, y + dy)) as u32)
                .sum();

            if neighbour_count < 4 {
                count += 1;
            }
        }

        count.into()
    }

    fn part2(&self) -> Output {
        let mut count: u64 = 0;
        let mut locations = self.locations.clone();
        let neighbours = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        loop {
            let mut removal_list = Vec::<(i32, i32)>::new();

            for &(x, y) in &locations {
                let neighbour_count: u32 = neighbours
                    .into_iter()
                    .map(|(dx, dy)| locations.contains(&(x + dx, y + dy)) as u32)
                    .sum();

                if neighbour_count < 4 {
                    count += 1;
                    removal_list.push((x, y));
                }
            }

            if removal_list.is_empty() {
                break;
            }

            for (x, y) in removal_list.drain(..) {
                locations.remove(&(x, y));
            }
        }

        count.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common_v2::{example, solution};

    example!(
        p1,
        p1_example_1,
        "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.",
        13_u64
    );
    solution!(p1, p1_solution, 1478_u64);

    example!(
        p2,
        p2_example_1,
        "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.",
        43_u64
    );

    solution!(p2, p2_solution, 9120_u64);
}
