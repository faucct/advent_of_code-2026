use std::cell::Cell;

fn connections_symbol(connections: [bool; 4]) -> Option<u8> {
    Some(match connections {
        [true, false, false, true] => b'|',
        [false, true, true, false] => b'-',
        [true, true, false, false] => b'J',
        [true, false, true, false] => b'L',
        [false, true, false, true] => b'7',
        [false, false, true, true] => b'F',
        _ => return None,
    })
}

fn connections(b: u8) -> [bool; 4] {
    match b {
        b'|' => [true, false, false, true],
        b'-' => [false, true, true, false],
        b'J' => [true, true, false, false],
        b'L' => [true, false, true, false],
        b'7' => [false, true, false, true],
        b'F' => [false, false, true, true],
        b'.' => [true; 4],
        _ => [false; 4],
    }
}

fn deduce(input: String) -> Vec<String> {
    fn rec(map: &[&[Cell<u8>]], curr: (usize, usize)) {
        if let Some(cell) = map
            .get(curr.0)
            .and_then(|row| row.get(curr.1))
            .map(|cell| cell.get())
        {
            if cell != b'.' {
                return;
            }
            let neighbours = [
                ((curr.0.wrapping_sub(1), curr.1), b"F7|"),
                ((curr.0, curr.1.wrapping_sub(1)), b"F-L"),
                ((curr.0, curr.1 + 1), b"J7-"),
                ((curr.0 + 1, curr.1), b"J|L"),
            ]
            .map(|(next, connections)| {
                (
                    next,
                    connections,
                    map.get(next.0)
                        .and_then(|row| row.get(next.1))
                        .map(|cell| cell.get())
                        .unwrap_or(b'#'),
                )
            });
            map[curr.0][curr.1].set(
                match neighbours.map(|neighbour| neighbour.1.contains(&neighbour.2)) {
                    [true, false, false, true] => b'|',
                    [false, true, true, false] => b'-',
                    [true, true, false, false] => b'J',
                    [true, false, true, false] => b'L',
                    [false, true, false, true] => b'7',
                    [false, false, true, true] => b'F',
                    _ => match neighbours
                        .map(|neighbour| neighbour.2 == b'.' || neighbour.1.contains(&neighbour.2))
                    {
                        [true, false, false, true] => b'|',
                        [false, true, true, false] => b'-',
                        [true, true, false, false] => b'J',
                        [true, false, true, false] => b'L',
                        [false, true, false, true] => b'7',
                        [false, false, true, true] => b'F',
                        _ => return,
                    },
                },
            );
            for neighbour in neighbours {
                rec(map, neighbour.0);
            }
        }
    }
    fn rec2(
        map: &[&[Cell<u8>]],
        mut prev: (usize, usize),
        start: (usize, usize),
        remaining: usize,
    ) -> bool {
        if remaining == 0 {
            return true;
        }
        let remaining = remaining - 1;
        println!("{remaining}");
        {
            let [prev, start] = [prev, start].map(|(x, y)| connections(map[x][y].get()));
            if !(0..).zip(prev).any(|(i, prev)| prev && start[3 - i]) {
                return false;
            }
        }
        let mut curr = start;
        loop {
            let neighbours = [
                (curr.0.wrapping_sub(1), curr.1),
                (curr.0, curr.1.wrapping_sub(1)),
                (curr.0, curr.1 + 1),
                (curr.0 + 1, curr.1),
            ];
            match map[curr.0][curr.1].get() {
                b'.' => {
                    let mut directions = b"|-JL7F";
                    // directions.sort_unstable_by_key(|i| );
                    return directions.into_iter().any(|&b| {
                        if !(0..).zip(neighbours).all(|(i, next)| {
                            let cell = map
                                .get(next.0)
                                .and_then(|row| row.get(next.1))
                                .map(|cell| cell.get())
                                .unwrap_or(b'#');
                            if connections(b)[i] {
                                connections(cell)[3 - i]
                            } else {
                                !connections(cell)[3 - i] || cell == b'.'
                            }
                        }) {
                            return false;
                        }
                        map[curr.0][curr.1].set(b);
                        if rec2(map, prev, curr, remaining) {
                            true
                        } else {
                            map[curr.0][curr.1].set(b'.');
                            false
                        }
                    });
                }
                b => {
                    if let Some(next) = (0..).zip(connections(b)).find_map(|(i, connected)| {
                        let next = neighbours[i];
                        if connected && next != prev {
                            {
                                if !map
                                    .get(next.0)
                                    .and_then(|row| row.get(next.1))
                                    .map(|cell| connections(cell.get()))
                                    .unwrap_or([false; 4])[3 - i]
                                {
                                    return None;
                                }
                            }
                            Some(next)
                        } else {
                            None
                        }
                    }) {
                        if next == start {
                            return false;
                        }
                        prev = curr;
                        curr = next;
                    } else {
                        return false;
                    }
                }
            }
        }
    }
    let mut map = input
        .trim()
        .lines()
        .map(|line| Vec::from_iter(line.bytes()))
        .collect::<Vec<_>>();
    {
        let map = map
            .iter_mut()
            .map(|line| Cell::from_mut(line.as_mut_slice()).as_slice_of_cells())
            .collect::<Vec<_>>();
        for i in 0..map.len() {
            for j in 0..map[0].len() {
                rec(&map, (i, j));
            }
        }
        let mut remaining = 0;
        for &line in &map {
            for cell in line {
                if cell.get() == b'.' {
                    remaining += 1;
                }
            }
        }
        assert!(rec2(&map, (0, 0), (0, 1), remaining));
    }
    map.into_iter()
        .map(|line| String::from_utf8(line).unwrap())
        .collect()
}

fn answer(input: String) -> i64 {
    let map = deduce(input);
    for row in &map {
        println!("{row}");
    }
    let mut time = 0;
    for (top, row) in (0..).zip(map) {
        for (left, cell) in (0..).zip(row.bytes()) {
            let cell = match cell {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };
            time += cell * (1 + top + 1000 * left);
        }
    }
    time
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
"
            .trim(),
            deduce(
                "\
...#..
......
F...F.
L..7..
......
...#..
"
                .to_string()
            )
            .join("\n")
        );
        assert_eq!(
            662985,
            answer(
                "\
...#..
......
F...F.
L..7..
......
...#..
"
                .to_string()
            )
        );
    }

    #[test]
    fn example2() {
        assert_eq!(
            "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
"
            .trim(),
            deduce(
                "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"
                .to_string()
            )
            .join("\n")
        );
        assert_eq!(
            2663193,
            answer(
                "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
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
