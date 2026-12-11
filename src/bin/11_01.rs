fn answer(mut acc: i64, input: String) -> i64 {
    for line in input.trim().lines() {
        let instruction = line.trim_prefix("acc = ");
        let instruction = if let Some((instruction, when)) = instruction.split_once(" if ") {
            if let Some(lesser) = when.strip_prefix("acc < ") {
                if lesser.parse::<i64>().unwrap() <= acc {
                    continue;
                }
            } else if let Some(greater) = when.strip_prefix("acc > ") {
                if acc <= greater.parse::<i64>().unwrap() {
                    continue;
                }
            } else {
                panic!()
            }
            instruction
        } else {
            instruction
        };
        if let Some(add) = instruction.strip_prefix("acc + ") {
            acc += add.parse::<i64>().unwrap();
        } else if let Some(sub) = instruction.strip_suffix(" - acc") {
            acc = sub.parse::<i64>().unwrap() - acc;
        } else {
            panic!();
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            3545,
            answer(
                2026,
                "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"
                .to_string()
            )
        );
    }
}

fn main() {
    println!(
        "{}",
        answer(2026, std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
