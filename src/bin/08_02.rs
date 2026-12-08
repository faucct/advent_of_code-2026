fn answer(input: String) -> String {
    enum Step {
        Seed(String),
        Step(Box<Extended>, usize),
    }
    struct Extended {
        len: usize,
        step: Step,
    }
    let [seed, start, length] = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let start = start.parse::<usize>().unwrap() + 100000000000000;
    let length = length.parse::<usize>().unwrap();
    let mut extended = Extended {
        len: seed.len(),
        step: Step::Seed(seed.to_string()),
    };
    for n in 1.. {
        if start + length <= extended.len {
            let password = (0..length)
                .map(|i| {
                    let mut i = start - 1 + i;
                    let mut extended = &extended;
                    loop {
                        match &extended.step {
                            Step::Seed(seed) => return seed.as_bytes()[i] as char,
                            Step::Step(step, n) => {
                                i = if i < step.len {
                                    i
                                } else {
                                    2 * n - 2 - (i - step.len)
                                };
                                extended = &step;
                            }
                        }
                    }
                })
                .collect();
            while let Step::Step(step, _) = extended.step {
                extended = *step;
            }
            return password;
        }
        extended = Extended {
            len: extended.len + n,
            step: Step::Step(Box::new(extended), n),
        };
    }
    panic!()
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
