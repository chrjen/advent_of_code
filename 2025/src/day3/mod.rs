use common_v2::prelude::*;

pub struct Solution;

pub struct State {
    battery_banks: Box<[Box<[u64]>]>,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 3: Lobby";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        let input = String::from_utf8_lossy(input);
        let mut battery_banks: Vec<_> = Vec::new();
        for line in input.lines() {
            battery_banks.push(
                line.chars()
                    .map(|c| c.to_digit(10).expect("digit 0-9").into())
                    .collect(),
            );
        }

        Box::new(State {
            battery_banks: battery_banks.into_boxed_slice(),
        })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut joltage: u64 = 0;

        for bank in &self.battery_banks {
            let (index, first_digit) = bank[..bank.len()]
                .iter()
                .enumerate()
                .rev()
                .skip(1)
                .max_by_key(|(_, joltage)| *joltage)
                .expect("bank should have at least two joltage rating");

            let second_digit = bank[..bank.len()]
                .iter()
                .skip(index + 1)
                .max()
                .expect("bank should have at least two joltage rating");

            joltage += first_digit * 10 + second_digit
        }

        joltage.into()
    }

    fn part2(&self) -> Output {
        const NUM_BATTERIES: usize = 12;

        let mut joltage: u64 = 0;

        for bank in &self.battery_banks {
            let mut i = 0;

            for j in (0..NUM_BATTERIES).rev() {
                let digit;
                (i, digit) = bank[..bank.len()]
                    .iter()
                    .enumerate()
                    .skip(i)
                    .rev()
                    .skip(j)
                    .max_by_key(|(_, joltage)| *joltage)
                    .map(|(i, joltage)| (i + 1, joltage))
                    .expect("bank should have at least enough joltage rating");

                joltage += digit * 10_u64.pow(j as u32);
            }
        }

        joltage.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common_v2::{example, solution};

    example!(p1, p1_example_1, "987654321111111", 98_u64);
    example!(p1, p1_example_2, "811111111111119", 89_u64);
    example!(p1, p1_example_3, "234234234234278", 78_u64);
    example!(p1, p1_example_4, "818181911112111", 92_u64);
    example!(
        p1,
        p1_example_5,
        "987654321111111
811111111111119
234234234234278
818181911112111",
        357_u64
    );
    solution!(p1, p1_solution, 17324_u64);

    example!(p2, p2_example_1, "987654321111111", 987654321111_u64);
    example!(p2, p2_example_2, "811111111111119", 811111111119_u64);
    example!(p2, p2_example_3, "234234234234278", 434234234278_u64);
    example!(p2, p2_example_4, "818181911112111", 888911112111_u64);
    example!(
        p2,
        p2_example_5,
        "987654321111111
811111111111119
234234234234278
818181911112111",
        3121910778619_u64
    );

    solution!(p2, p2_solution, 171846613143331_u64);
}
