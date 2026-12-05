pub const SOLUTION: common::Solution = common::Solution {
    name: "Day 4: Perilous Pie",
    input: std::include_bytes!("input"),
    solve: self::solve,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarCode {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for BarCode {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Unknown),
            c => Err(format!("{c} is not a valid character")),
        }
    }
}

fn find_min_barcode_program(barcode: &[BarCode]) -> Box<[BarCode]> {
    'outer: for n in 1..=barcode.len() {
        let mut program: Box<[BarCode]> = [BarCode::Unknown].into_iter().cycle().take(n).collect();

        for (i, code) in (0..program.len()).cycle().zip(barcode.iter().copied()) {
            let instruction = *program.get(i).unwrap();
            match (code, instruction) {
                (BarCode::Unknown, _) => {} // Do nothing.
                (c, BarCode::Unknown) => {
                    program[i] = c;
                }
                (c, i) if c != i => {
                    continue 'outer;
                }
                _ => {} // Do nothing
            }
        }

        return program;
    }
    unreachable!("Each barcode is its own program, so should always exist")
}

pub fn solve(input: &[u8]) -> (String, String) {
    let input = String::from_utf8_lossy(input);
    let input = input.as_ref();

    let barcodes: Box<[Box<[BarCode]>]> = input
        .lines()
        .map(|line| line.chars().flat_map(|c| c.try_into()).collect())
        .collect();

    // Part 1
    let mut part1: usize = 0;
    for barcode in barcodes.iter() {
        part1 += find_min_barcode_program(barcode).len();
    }

    // Part 2
    let barcode: Box<[BarCode]> = barcodes.iter().flatten().copied().collect();
    let part2 = find_min_barcode_program(&barcode).len();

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
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        "16"
    );
    solution!(p1, p1_solution, "7902");

    // Part 2
    example!(
        p2,
        p2_example_1,
        "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        "16"
    );
    solution!(p2, p2_solution, "1928");
}
