use common_v2::prelude::*;

use std::collections::HashSet;

pub struct Solution;

pub struct State {
    num_connections: usize,
    boxes: Box<[(i64, i64, i64)]>,
}

impl Solver for Solution {
    fn title() -> &'static str {
        return "Day 8: Playground";
    }

    fn input() -> &'static [u8] {
        static INPUT: &'static [u8] = std::include_bytes!("input");
        return &INPUT;
    }

    fn initial(input: &[u8]) -> Box<dyn PartSolver + 'static> {
        Solution::_initial(1000, input)
    }
}

impl Solution {
    fn _initial(num_connections: usize, input: &[u8]) -> Box<State> {
        let input = String::from_utf8_lossy(input);

        let mut boxes = Vec::new();
        for line in input.lines() {
            let mut iter = line.splitn(3, ',');
            let x = iter.next().expect("x-value").parse().expect("x is number");
            let y = iter.next().expect("y-value").parse().expect("y is number");
            let z = iter.next().expect("z-value").parse().expect("z is number");
            boxes.push((x, y, z));
        }

        Box::new(State {
            num_connections: num_connections,
            boxes: boxes.into(),
        })
    }
}

impl PartSolver for State {
    fn part1(&self) -> Output {
        let mut distances: Vec<(i64, (usize, usize))> = Vec::new();

        for (i, (x0, y0, z0)) in self.boxes.iter().copied().enumerate() {
            for (j, (x1, y1, z1)) in (i + 1..).zip(self.boxes.iter().copied().skip(i + 1)) {
                let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
                distances.push((dx * dx + dy * dy + dz * dz, (i, j)));
            }
        }

        distances.sort_unstable_by(|(d0, _), (d1, _)| d1.cmp(d0));

        let mut clusters: Vec<HashSet<usize>> = Vec::new();
        for _ in 0..self.num_connections {
            let (_, (a, b)) = distances.pop().expect("should be enough connections");

            let mut cluster_a = None;
            let mut cluster_b = None;
            for cluster in clusters.iter_mut() {
                if cluster.contains(&a) {
                    cluster_a = Some(cluster);
                } else if cluster.contains(&b) {
                    cluster_b = Some(cluster);
                }
            }

            match (cluster_a, cluster_b) {
                (None, None) => clusters.push(HashSet::from([a, b])),
                (None, Some(cluster_b)) => {
                    cluster_b.insert(a);
                }
                (Some(cluster_a), None) => {
                    cluster_a.insert(b);
                }
                (Some(cluster_a), Some(cluster_b)) => cluster_a.extend(cluster_b.drain()),
            }
        }

        clusters.sort_unstable_by(|a, b| b.len().cmp(&a.len()));

        Output::UInt(
            clusters
                .into_iter()
                .map(|cluster| cluster.len())
                .take(3)
                .product::<usize>() as u128,
        )
    }

    fn part2(&self) -> Output {
        let mut distances: Vec<(i64, (usize, usize))> = Vec::new();

        for (i, (x0, y0, z0)) in self.boxes.iter().copied().enumerate() {
            for (j, (x1, y1, z1)) in (i + 1..).zip(self.boxes.iter().copied().skip(i + 1)) {
                let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
                distances.push((dx * dx + dy * dy + dz * dz, (i, j)));
            }
        }

        distances.sort_unstable_by(|(d0, _), (d1, _)| d1.cmp(d0));

        let mut clusters: Vec<HashSet<usize>> = Vec::new();
        let output = loop {
            let (_, (a, b)) = distances.pop().expect("should be enough connections");

            let mut cluster_a = None;
            let mut cluster_b = None;
            for cluster in clusters.iter_mut() {
                if cluster.contains(&a) {
                    cluster_a = Some(cluster);
                } else if cluster.contains(&b) {
                    cluster_b = Some(cluster);
                }
            }

            match (cluster_a, cluster_b) {
                (None, None) => clusters.push(HashSet::from([a, b])),
                (None, Some(cluster_b)) => {
                    cluster_b.insert(a);
                }
                (Some(cluster_a), None) => {
                    cluster_a.insert(b);
                }
                (Some(cluster_a), Some(cluster_b)) => cluster_a.extend(cluster_b.drain()),
            }

            if clusters.iter().map(|cluster| cluster.len()).sum::<usize>() == self.boxes.len() {
                break self.boxes[a].0 * self.boxes[b].0;
            }
        };

        output.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common_v2::{example, solution};

    #[test]
    fn p1_example_1() {
        println!(
            "input: {}",
            "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689"
        );
        let result = Solution::_initial(
            10,
            str::as_bytes(
                "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689",
            ),
        )
        .part1();
        assert_eq!(result, Output::from(40_u64));
    }
    solution!(p1, p1_solution, 66912_u64);

    example!(
        p2,
        p2_example_1,
        "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689
",
        25272_i64
    );

    solution!(p2, p2_solution, 724454082_i64);
}
