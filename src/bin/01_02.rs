fn answer(input: String) -> i32 {
    let mut common = std::collections::HashMap::new();
    for line in input.lines() {
        if !line.is_empty() {
            *common.entry(line.parse::<i32>().unwrap()).or_insert(0) += 1;
        }
    }
    let mut common = std::collections::BinaryHeap::from_iter(
        common
            .into_iter()
            .map(|common| (std::cmp::Reverse(common.1), common.0)),
    );
    (0..3).map(|_| common.pop().unwrap().1).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            193050,
            answer(
                "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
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
