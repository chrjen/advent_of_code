mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day_ex1;
mod day_ex2;

use common_v2::prelude::*;

use miette::Result;

fn main() -> Result<()> {
    println!("{}", day6::Solution::title());
    let parts = day6::Solution::initial(day6::Solution::input());

    println!("Part 1: {}", parts.part1());
    println!("Part 2: {}", parts.part2());

    Ok(())
}
