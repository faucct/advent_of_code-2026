use std::cell::Cell;

const TRACES: [u8; 6] = *b"-|FL7J";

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

fn print_map(map: &[&[Cell<u8>]]) {
    for row in map {
        for cell in *row {
            print!("{}", cell.get() as char);
        }
        println!();
    }
}

fn symbols(map: &[&[Cell<u8>]], curr: (usize, usize)) -> [u8; 6] {
    let mut symbols = *b"-|FL7J";
    let neighbours = [
        (curr.0.wrapping_sub(1), curr.1),
        (curr.0, curr.1.wrapping_sub(1)),
        (curr.0, curr.1 + 1),
        (curr.0 + 1, curr.1),
    ];
    for b in &mut symbols {
        if !(0..).zip(neighbours).all(|(i, next)| {
            let cell = map
                .get(next.0)
                .and_then(|row| row.get(next.1))
                .map(|cell| cell.get())
                .unwrap_or(b'#');
            if connections(*b)[i] {
                connections(cell)[3 - i]
            } else {
                !connections(cell)[3 - i] || cell == b'.'
            }
        }) {
            *b = 0;
        }
    }
    symbols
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
                    return symbols(map, curr).into_iter().any(|b| {
                        if b == 0 {
                            return false;
                        }
                        // println!("in");
                        map[curr.0][curr.1].set(b);
                        if rec2(map, prev, curr, remaining) {
                            true
                        } else {
                            map[curr.0][curr.1].set(b'.');
                            // println!("out");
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
                            // for row in map {
                            //     for cell in *row {
                            //         print!("{}", cell.get() as char);
                            //     }
                            //     println!();
                            // }
                            println!("{remaining}");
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

    type DSU = std::cell::Cell<(usize, usize)>;
    fn root(dsu: &[DSU], i: usize) -> &DSU {
        let node = &dsu[i];
        if node.get().1 == 0 {
            let root = root(dsu, node.get().0);
            node.set((root.get().0, 0));
            root
        } else {
            node
        }
    }

    fn rec3(dsu: &[DSU], map: &[&[Cell<u8>]], curr: (usize, usize)) {
        if let Some(cell) = map.get(curr.0).and_then(|row| row.get(curr.1)) {
            match cell.get() {
                b'#' | b' ' => return,
                b'.' => {
                    cell.set(b' ');
                    for (next, traces) in [
                        ((curr.0.wrapping_sub(1), curr.1), b"|7F"),
                        ((curr.0, curr.1.wrapping_sub(1)), b"-FL"),
                        ((curr.0, curr.1 + 1), b"-J7"),
                        ((curr.0 + 1, curr.1), b"L|J"),
                    ] {
                        if let Some(cell) = map.get(next.0).and_then(|row| row.get(next.1)) {
                            if traces.contains(&cell.get()) {
                                print!("{}, ", root(dsu, next.0 * map[0].len() + next.1).get().0)
                            } else {
                                rec3(dsu, map, next);
                            }
                        }
                    }
                }
                _ => {}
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
        let dsu = (0..map.len() * map[0].len())
            .map(|i| std::cell::Cell::new((i, 1)))
            .collect::<Vec<_>>();
        for (i, &line) in (0usize..).zip(&map) {
            for (j, cell) in (0usize..).zip(line) {
                for next in match cell.get() {
                    b'|' => [(i.wrapping_sub(1), j), (i.wrapping_add(1), j)],
                    b'-' => [(i, j.wrapping_sub(1)), (i, j.wrapping_add(1))],
                    b'J' => [(i.wrapping_sub(1), j), (i, j.wrapping_sub(1))],
                    b'L' => [(i.wrapping_sub(1), j), (i, j.wrapping_add(1))],
                    b'7' => [(i.wrapping_add(1), j), (i, j.wrapping_sub(1))],
                    b'F' => [(i.wrapping_add(1), j), (i, j.wrapping_add(1))],
                    _ => continue,
                } {
                    if let Some(cell) = map.get(next.0).and_then(|row| row.get(next.1)) {
                        match cell.get() {
                            b'#' | b'.' => {}
                            _ => {
                                let [a, b] =
                                    [(i, j), next].map(|(i, j)| root(&dsu, i * map[0].len() + j));
                                if a != b {
                                    let (child, root) = if a.get().1 < b.get().1 {
                                        (a, b)
                                    } else {
                                        (b, a)
                                    };
                                    root.update(|root| {
                                        (root.0, root.1 + child.replace((root.0, 0)).1)
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut total_dots = 0;
        for &line in &map {
            for cell in line {
                if cell.get() == b'.' {
                    total_dots += 1;
                }
            }
        }
        loop {
            let mut converged = true;
            let mut components = 0;
            for (i, &line) in (0usize..).zip(&map) {
                for (j, cell) in (0usize..).zip(line) {
                    if cell.get() == b'.' {
                        components += 1;

                        fn outcomes(
                            map: &Vec<&[Cell<u8>]>,
                            dots_visited: &std::collections::HashMap<(usize, usize), Cell<u8>>,
                            mut dots: &[(usize, usize)],
                            open: &[[(usize, usize); 2]],
                            dsu: &[DSU],
                            commit: bool,
                        ) -> usize {
                            if let Some(&dot) = dots.split_off_first() {
                                let mut sum = 0;
                                // println!("{:?}", symbols(map, dot));
                                for b in symbols(map, dot).into_iter() {
                                    if b != 0 {
                                        map[dot.0][dot.1].set(b);
                                        let outcomes =
                                            outcomes(map, dots_visited, dots, open, dsu, commit);
                                        sum += outcomes;
                                        if outcomes != 0 {
                                            dots_visited[&dot].update(|visited| {
                                                visited
                                                    | (1 << TRACES
                                                        .into_iter()
                                                        .position(|trace| trace == b)
                                                        .unwrap())
                                            });
                                        }
                                        if commit && sum != 0 {
                                            return 1;
                                        }
                                        map[dot.0][dot.1].set(b'.');
                                    }
                                }
                                sum
                            } else {
                                let open = open.into_iter().map(|&[trace, dot]| {
                                    let mut prev = trace;
                                    let mut curr = dot;
                                    while dots_visited.contains_key(&curr) {
                                        let (i, j) = curr;
                                        let next = match map[curr.0][curr.1].get() {
                                            b'|' => {
                                                [(i.wrapping_sub(1), j), (i.wrapping_add(1), j)]
                                            }
                                            b'-' => {
                                                [(i, j.wrapping_sub(1)), (i, j.wrapping_add(1))]
                                            }
                                            b'J' => {
                                                [(i.wrapping_sub(1), j), (i, j.wrapping_sub(1))]
                                            }
                                            b'L' => {
                                                [(i.wrapping_sub(1), j), (i, j.wrapping_add(1))]
                                            }
                                            b'7' => {
                                                [(i.wrapping_add(1), j), (i, j.wrapping_sub(1))]
                                            }
                                            b'F' => {
                                                [(i.wrapping_add(1), j), (i, j.wrapping_add(1))]
                                            }
                                            _ => panic!(),
                                        };
                                        let next = if next[0] == prev { next[1] } else { next[0] };
                                        prev = curr;
                                        curr = next;
                                    }
                                    [trace, curr].map(|a| root(&dsu, a.0 * map[0].len() + a.1))
                                });
                                if open.clone().all(|[a, b]| a != b) {
                                    if commit {
                                        for [a, b] in open {
                                            let (root, child) = if a.get().1 < b.get().1 {
                                                (b, a)
                                            } else {
                                                (a, b)
                                            };
                                            root.update(|root| {
                                                (root.0, root.1 + child.replace((root.0, 0)).1)
                                            });
                                        }
                                    }
                                    1
                                } else {
                                    0
                                }
                            }
                        }

                        let mut dots_visited =
                            std::collections::HashMap::<(usize, usize), Cell<u8>>::from_iter([(
                                (i, j),
                                Cell::new(0),
                            )]);
                        let mut dots = vec![(i, j)];
                        let mut dots_explored = 0;
                        let mut open = Vec::new();
                        while let Some(&dot) = dots.get(dots_explored) {
                            dots_explored += 1;
                            for (next, matches) in [
                                ((dot.0.wrapping_sub(1), dot.1), b"|7F"),
                                ((dot.0, dot.1.wrapping_sub(1)), b"-FL"),
                                ((dot.0, dot.1 + 1), b"-J7"),
                                ((dot.0 + 1, dot.1), b"L|J"),
                            ] {
                                if let Some(cell) = map.get(next.0).and_then(|row| row.get(next.1))
                                {
                                    match cell.get() {
                                        b'#' => continue,
                                        b'.' => {
                                            if dots_visited.insert(next, Cell::new(0)).is_none() {
                                                dots.push(next)
                                            }
                                        }
                                        b => {
                                            if matches.contains(&b) {
                                                open.push([next, dot]);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // println!("{dots:?}");
                        // println!("{open:?}");
                        match outcomes(&map, &dots_visited, &dots, &open, &dsu, false) {
                            0 => {
                                for row in &map {
                                    for cell in *row {
                                        print!("{}", cell.get() as char);
                                    }
                                    println!();
                                }
                                panic!("{i} {j}");
                            }
                            1 => {
                                assert_eq!(
                                    1,
                                    outcomes(&map, &dots_visited, &dots, &open, &dsu, true)
                                );
                                converged = false;
                            }
                            outcomes => println!("{i} {j} {outcomes}"),
                        }
                        for (dot, visited) in dots_visited {
                            if visited.get().count_ones() == 1 {
                                map[dot.0][dot.1]
                                    .set(TRACES[visited.get().trailing_zeros() as usize]);
                                converged = false;
                            }
                        }
                    }
                }
            }
            if converged {
                break;
            }
            println!("{components}");
        }
        // panic!();

        let mut remaining = 0;
        for &line in &map {
            for cell in line {
                if cell.get() == b'.' {
                    remaining += 1;
                }
            }
        }
        for row in &map {
            for cell in *row {
                print!("{}", cell.get() as char);
            }
            println!();
        }
        println!("{remaining}");
        assert!(rec2(&map, (0, 0), (0, 1), remaining));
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
