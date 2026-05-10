use std::mem;

use common_v2::prelude::*;

use fxhash::{FxHashMap, FxHashSet};

pub struct Solution;

pub struct State {
    start: (i32, i32),
    splitters: FxHashSet<(i32, i32)>,
    max_y: i32,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 7: Laboratories";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        let input = String::from_utf8_lossy(input);

        let mut start = None;
        let mut splitters = FxHashSet::default();
        let mut max_y: i32 = 0;
        for (y, line) in input.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                match c {
                    'S' | 's' => start = Some((x as i32, y as i32)),
                    '^' => {
                        splitters.insert((x as i32, y as i32));
                    }
                    '.' => continue,
                    _ => panic!("found unknown character {c}"),
                }
            }
            max_y = max_y.max(y as i32);
        }

        Box::new(State {
            start: start.expect("should be a start point"),
            splitters,
            max_y,
        })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut split_count: u64 = 0;
        let mut beams: FxHashSet<(i32, i32)> = FxHashSet::default();
        let mut new_beams: FxHashSet<(i32, i32)> = FxHashSet::default();
        beams.insert(self.start);

        'outer: loop {
            for (x, y) in beams.drain() {
                if y == self.max_y {
                    break 'outer;
                }

                if self.splitters.contains(&(x, y + 1)) {
                    split_count += 1;
                    new_beams.insert((x - 1, y + 1));
                    new_beams.insert((x + 1, y + 1));
                } else {
                    new_beams.insert((x, y + 1));
                }
            }
            mem::swap(&mut beams, &mut new_beams);
        }

        split_count.into()
    }

    fn part2(&self) -> Output {
        let mut beams: FxHashMap<(i32, i32), u64> = FxHashMap::default();
        let mut new_beams: FxHashMap<(i32, i32), u64> = FxHashMap::default();
        beams.insert(self.start, 1);

        for _ in 0..self.max_y {
            for ((x, y), num_beams) in beams.drain() {
                if self.splitters.contains(&(x, y + 1)) {
                    *new_beams.entry((x - 1, y + 1)).or_default() += num_beams;
                    *new_beams.entry((x + 1, y + 1)).or_default() += num_beams;
                } else {
                    *new_beams.entry((x, y + 1)).or_default() += num_beams;
                }
            }
            mem::swap(&mut beams, &mut new_beams);
        }

        beams.into_values().sum::<u64>().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common_v2::{example, solution};

    example!(
        p1,
        p1_example_1,
        ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............",
        21_u64
    );
    solution!(p1, p1_solution, 1541_u64);

    example!(
        p2,
        p2_example_1,
        ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............",
        40_u64
    );

    solution!(p2, p2_solution, 80158285728929_u64);
}
