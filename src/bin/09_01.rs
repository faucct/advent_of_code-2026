use std::cell::Cell;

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
                        .unwrap_or(b'X'),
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
    }
    map.into_iter()
        .map(|line| String::from_utf8(line).unwrap())
        .collect()
}

fn answer(input: String) -> i64 {
    let map = deduce(input);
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
L.....
F..JF.
L..7..
F.....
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
            290521,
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
}

fn main() {
    println!(
        "{}",
        answer(std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
