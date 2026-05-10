use common_v2::prelude::*;

pub struct Solution;

pub struct State {
    ranges: Box<[(u64, u64)]>,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 2: Gift Shop";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        let input = String::from_utf8_lossy(input);
        let mut ranges: Vec<_> = Vec::new();
        for line in input.lines() {
            for range in line.split(',') {
                if range.is_empty() {
                    continue;
                }

                match range.split_once('-') {
                    Some((start, end)) => {
                        ranges.push((
                            start.parse().expect("valid integer"),
                            end.parse().expect("valid integer"),
                        ));
                    }
                    _ => panic!("Invalid range ({range})"),
                }
            }
        }

        Box::new(State {
            ranges: ranges.into_boxed_slice(),
        })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut total: u64 = 0;

        for (start, end) in self.ranges.iter().copied() {
            for number in start..=end {
                let log10 = number.ilog10();

                if log10 % 2 == 0 {
                    continue;
                }

                let mask = 10_u64.pow(log10.div_ceil(2)) + 1;

                if number % mask == 0 {
                    total += number;
                }
            }
        }

        total.into()
    }

    fn part2(&self) -> Output {
        let mut total: u64 = 0;

        for (start, end) in self.ranges.iter().copied() {
            'outer: for number in start..=end {
                if number < 10 {
                    continue;
                }

                let number_len = number.ilog10() + 1;

                for times in 2.. {
                    let seq_len = number_len.div_ceil(times);

                    if !number_len.is_multiple_of(times) {
                        continue;
                    }

                    let mask: u64 = (0..times).map(|i| 10_u64.pow(i * seq_len as u32)).sum();

                    if number % mask == 0 {
                        total += number;
                        continue 'outer;
                    }

                    if seq_len == 1 {
                        continue 'outer;
                    }
                }
            }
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
        p1_example_2,
        "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124",
        1227775554_u64
    );
    solution!(p1, p1_solution, 44854383294_u64);

    example!(
        p2,
        p2_example_1,
        "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124",
        4174379265_u64
    );

    solution!(p2, p2_solution, 55647141923_u64);
}
