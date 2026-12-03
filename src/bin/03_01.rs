fn answer(input: String) -> i32 {
    let mut hash_set = std::collections::HashSet::new();
    for (i, line) in (0..).zip(input.trim().lines()) {
        for (j, b) in line.bytes().enumerate() {
            if b == b'#' {
                hash_set.insert((i, j));
            }
        }
    }
    let mut count = 0;
    for a in &hash_set {
        for &b in &hash_set {
            if a.0 < b.0
                && a.1 < b.1
                && b.0 - a.0 == b.1 - a.1
                && hash_set.contains(&(a.0, b.1))
                && hash_set.contains(&(b.0, a.1))
            {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            5,
            answer(
                "\
#.#.#
.....
#.#.#
.....
#.#.#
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
