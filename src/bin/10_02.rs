fn answer(input: String) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            let width = region.lines().next().unwrap().len() + 1;
            let mut shelters = Vec::new();
            for (i, line) in (0..).zip(region.lines()) {
                for (j, cell) in (0..).zip(line.bytes()) {
                    match cell {
                        b'S' => {
                            let mut distances = vec![vec![usize::MAX; width]; region.len() / width];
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
                                            && region.as_bytes()[i * width + j] != b'#'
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
                            shelters.push(distances);
                        }
                        _ => {}
                    }
                }
            }
            let mut robots = [[usize::MAX; 2]; 12];
            let mut robots_len = 0;
            for (i, line) in (0..).zip(region.lines()) {
                for (j, cell) in (0..).zip(line.bytes()) {
                    match cell {
                        b'@' => {
                            robots[robots_len] = [i, j];
                            robots_len += 1;
                        }
                        _ => {}
                    }
                }
            }
            let mut min_steps = usize::MAX;
            let mut queue = std::collections::BinaryHeap::new();
            let mut robots_steps = std::collections::HashMap::new();
            queue.push((
                std::cmp::Reverse((
                    robots[..robots_len]
                        .iter()
                        .map(|&[x, y]| shelters.iter().map(|shelter| shelter[x][y]).min().unwrap())
                        .sum::<usize>(),
                    0,
                )),
                robots,
            ));
            robots_steps.insert(robots, 0);
            while let Some((queued, robots)) = queue.pop() {
                for (x, y) in [(usize::MAX, 0), (0, usize::MAX), (0, 1), (1, 0)] {
                    let mut robots = robots;
                    for robot in &mut robots[..robots_len] {
                        let [x, y] = [robot[0].wrapping_add(x), robot[1].wrapping_add(y)];
                        if region.as_bytes()[x * width + y] != b'#' {
                            *robot = [x, y];
                        }
                    }
                    let shelters = robots[..robots_len]
                        .iter()
                        .map(|&[x, y]| shelters.iter().map(|shelter| shelter[x][y]).min().unwrap());
                    let sum = shelters.clone().sum();
                    let max = shelters.max().unwrap();
                    let steps = queued.0.1 + 1;
                    if max == 0 {
                        min_steps = min_steps.min(steps);
                    };
                    if max + steps < min_steps {
                        let entry = robots_steps.entry(robots).or_insert(usize::MAX);
                        if steps < *entry {
                            *entry = steps;
                            queue.push((std::cmp::Reverse((sum, steps)), robots));
                        }
                    }
                }
            }
            min_steps
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example21() {
        assert_eq!(
            21,
            answer(
                "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"
                .to_string()
            )
        );
    }

    #[test]
    fn example16() {
        assert_eq!(
            16,
            answer(
                "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
"
                .to_string()
            )
        );
    }

    #[test]
    fn example34() {
        assert_eq!(
            34,
            answer(
                "\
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
