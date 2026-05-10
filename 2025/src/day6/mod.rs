use std::char;

use common_v2::prelude::*;

pub struct Solution;

#[derive(Debug, Clone, Copy, Default)]
enum Op {
    #[default]
    Add,
    Mul,
}

#[derive(Debug)]
struct Column {
    cells: Box<[u64]>,
    op: Op,
}

pub struct State {
    input: Box<str>,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 6: Trash Compactor";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        let input = String::from_utf8_lossy(input);

        Box::new(State {
            input: input.into(),
        })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut ops: Vec<Op> = Vec::new();
        let mut columns: Vec<Vec<u64>> = Vec::new();

        for line in self.input.lines() {
            for (i, cell) in line.split_whitespace().enumerate() {
                match cell.chars().nth(0) {
                    Some(c) if c.is_ascii_digit() => match columns.get_mut(i) {
                        Some(v) => v.push(cell.parse().expect("should be ascii digits")),
                        None => columns.push(vec![cell.parse().expect("should be ascii digits")]),
                    },
                    Some('+') => ops.push(Op::Add),
                    Some('*') => ops.push(Op::Mul),
                    Some(c) => panic!("Found unexpected character {c}"),
                    None => continue,
                }
            }
        }

        columns
            .into_iter()
            .zip(ops.into_iter())
            .map(|(cells, op)| Column {
                op,
                cells: cells.into_boxed_slice(),
            })
            .map(|column| match column.op {
                Op::Add => column.cells.iter().sum::<u64>(),
                Op::Mul => column.cells.iter().product(),
            })
            .sum::<u64>()
            .into()
    }

    fn part2(&self) -> Output {
        let lines: Box<[Box<[char]>]> = self
            .input
            .lines()
            .map(|s| s.chars().collect::<Box<[char]>>())
            .collect();

        let max_digits = lines.len() - 1;

        let mut columns: Vec<Column> = Vec::new();
        let mut op = Op::Add;
        let mut cells: Vec<u64> = Vec::new();
        for (i, c) in lines
            .last()
            .expect("there should be at least one line")
            .iter()
            .copied()
            .enumerate()
        {
            match c {
                '+' => {
                    let cells2 = cells;
                    cells = Vec::new();
                    columns.push(Column {
                        op,
                        cells: cells2.into(),
                    });
                    op = Op::Add
                }
                '*' => {
                    let cells2 = cells;
                    cells = Vec::new();
                    columns.push(Column {
                        op,
                        cells: cells2.into(),
                    });
                    op = Op::Mul
                }
                ' ' => (),
                c => panic!("found unexpected char {c}"),
            }

            let mut cell: Option<u64> = None;
            for j in 0..max_digits {
                match lines[j][i] {
                    ' ' => continue,
                    c => {
                        cell = Some(
                            *cell.get_or_insert_default() * 10
                                + c.to_digit(10).expect("should be a valid digit") as u64,
                        )
                    }
                }
            }

            if let Some(cell) = cell {
                cells.push(cell);
            }
        }

        columns.push(Column {
            op,
            cells: cells.into(),
        });

        columns
            .into_iter()
            .map(|column| match column.op {
                Op::Add => column.cells.iter().sum::<u64>(),
                Op::Mul => column.cells.iter().product(),
            })
            .sum::<u64>()
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common_v2::{example, solution};

    example!(
        p1,
        p1_example_1,
        "123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ",
        4277556_u64
    );
    solution!(p1, p1_solution, 5552221122013_u64);

    example!(
        p2,
        p2_example_1,
        "123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ",
        3263827_u64
    );

    solution!(p2, p2_solution, 11371597126232_u64);
}
