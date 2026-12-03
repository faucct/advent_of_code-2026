fn answer(input: String) -> i32 {
    let mut hash_set = std::collections::HashSet::new();
    for (i, line) in (0..).zip(input.trim().lines()) {
        for (j, b) in line.bytes().enumerate() {
            if b == b'#' {
                hash_set.insert((i as isize * 2, j as isize * 2));
            }
        }
    }
    let mut count = 0;
    for &a in &hash_set {
        for &b in &hash_set {
            if a != b {
                let middle = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                if hash_set.contains(&((middle.0 + middle.1 - a.1, middle.1 - middle.0 + a.0)))
                    && hash_set.contains(&((middle.0 - middle.1 + a.1, middle.1 + middle.0 - a.0)))
                {
                    count += 1;
                }
            }
        }
    }
    count / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        assert_eq!(
            1,
            answer(
                "\
....#..
.......
#......
.......
......#
.......
..#....
"
                .to_string()
            )
        );
    }

    #[test]
    fn example6() {
        assert_eq!(
            6,
            answer(
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
                .to_string()
            )
        );
    }

    #[test]
    fn example196() {
        assert_eq!(
            196,
            answer(
                "\
#######
#######
#######
#######
#######
#######
#######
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
