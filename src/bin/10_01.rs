fn answer(input: String) -> usize {
    fn rec(
        min: &mut usize,
        sum: usize,
        shelters: &mut [(usize, usize)],
        mut robots: &[Vec<Vec<usize>>],
    ) {
        if let Some(robot) = robots.split_off_first() {
            for shelter in 0..shelters.len() {
                shelters.swap(0, shelter);
                let (i, j) = shelters[0];
                let sum = sum.saturating_add(robot[i][j]);
                if *min < sum {
                    return;
                }
                rec(min, sum, &mut shelters[1..], robots);
                shelters.swap(0, shelter);
            }
        } else {
            *min = sum.min(*min);
        }
    }
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            let dims = region.lines().next().unwrap().len();
            let dims = (region.len() / dims, dims);
            let mut shelters = Vec::new();
            let mut robots = Vec::new();
            for (i, line) in (0..).zip(region.lines()) {
                for (j, cell) in (0..).zip(line.bytes()) {
                    match cell {
                        b'@' => {
                            let mut distances = vec![vec![usize::MAX; dims.1]; dims.0];
                            distances[i][j] = 0;
                            let mut queue = std::collections::VecDeque::new();
                            queue.push_back((i, j));
                            let mut distance = 1;
                            let mut epoch_len = 1;
                            while let Some((i, j)) = queue.pop_front() {
                                for (i, j) in [
                                    (i.wrapping_sub(1), j),
                                    (i, j.wrapping_sub(1)),
                                    (i, j + 1),
                                    (i + 1, j),
                                ] {
                                    if let Some(cell_distance) =
                                        distances.get_mut(i).and_then(|line| line.get_mut(j))
                                    {
                                        if *cell_distance == usize::MAX
                                            && region.as_bytes()[i * (dims.1 + 1) + j] != b'#'
                                        {
                                            *cell_distance = distance;
                                            queue.push_back((i, j));
                                        }
                                    }
                                }
                                epoch_len -= 1;
                                if epoch_len == 0 {
                                    distance += 1;
                                    epoch_len = queue.len();
                                }
                            }
                            robots.push(distances);
                        }
                        b'S' => shelters.push((i, j)),
                        _ => {}
                    }
                }
            }
            let mut min = usize::MAX;
            for robot in &robots {
                for shelter in &shelters {
                    println!("{}", robot[shelter.0][shelter.1]);
                }
                println!();
            }
            rec(&mut min, 0, &mut shelters, &robots);
            min
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            48384,
            answer(
                "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"
                .to_string()
            )
        );
    }
}

fn main() {
    println!(
        "{}",
        answer(std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
