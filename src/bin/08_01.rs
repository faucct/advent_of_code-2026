fn answer(input: String) -> String {
    let [seed, start, length] = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let mut seed = seed.to_string();
    let start = start.parse::<usize>().unwrap();
    let length = length.parse::<usize>().unwrap();
    for n in 0.. {
        if start + length <= seed.len() {
            seed.truncate(start + length - 1);
            seed.drain(..start - 1);
            return seed;
        }
        for i in (n..=2 * n).rev() {
            seed.push(seed.as_bytes()[i] as char);
        }
    }
    panic!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            "dceacbed",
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
