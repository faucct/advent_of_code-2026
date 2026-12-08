fn answer(input: String) -> String {
    let [seed, start, length] = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let start = start.parse::<usize>().unwrap() + 100000000000000;
    let length = length.parse::<usize>().unwrap();
    let mut indices = (start - 1..).take(length).collect::<Vec<_>>();
    for n in (1..=(start + length).isqrt() * 2).rev() {
        let len = seed.len() + n * (n - 1) / 2;
        for i in &mut indices {
            while let Some(j) = i.checked_sub(len) {
                *i = 2 * n - 2 - j;
            }
        }
    }
    indices
        .into_iter()
        .map(|i| seed.as_bytes()[i] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            "edebcaac",
            answer(
                "\
Seed: abcde
Password start: 60
Password length: 8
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
