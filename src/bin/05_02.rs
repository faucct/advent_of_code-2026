fn answer(input: String) -> i32 {
    let mut vec = vec![0];
    let mut hash_set = std::collections::HashSet::new();
    loop {
        let mut converged = true;
        hash_set.extend(vec.iter());
        for button in input.trim().split_whitespace() {
            let button = button.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
            for &prev in &vec {
                let a = match button.chars().next().unwrap() {
                    'b' => prev / 10,
                    'o' => {
                        let mut oct = 0;
                        let mut tens = 1;
                        let mut prev = prev;
                        while prev != 0 {
                            oct += (prev % 8) * tens;
                            prev /= 8;
                            tens *= 10;
                        }
                        oct
                    }
                    '*' => prev * button.strip_prefix("*").unwrap().parse::<i32>().unwrap(),
                    '/' => prev / button.strip_prefix("/").unwrap().parse::<i32>().unwrap(),
                    _ => {
                        if let Some((a, b)) = button.split_once("->") {
                            let a = a.parse().unwrap();
                            let b = b.parse().unwrap();
                            if a == 0 && prev == 0 {
                                b
                            } else {
                                let mut next = 0;
                                let mut prev = prev;
                                let mut tens = 1;
                                while prev != 0 {
                                    next += if prev % 10 == a { b } else { prev % 10 } * tens;
                                    tens *= 10;
                                    prev /= 10;
                                }
                                next
                            }
                        } else {
                            let button = button.parse::<i32>().unwrap();
                            prev * 10i32.pow(button.ilog10() + 1) as i32 + button
                        }
                    }
                };
                if a != 0 && a.ilog10() <= 3 {
                    if hash_set.insert(a) {
                        converged = false;
                    }
                }
            }
        }
        vec.clear();
        vec.extend(hash_set.drain());
        if converged {
            break;
        }
    }
    vec.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            35332647,
            answer(
                "\
[9] [*9] [/2] [1->9] [oct] [bksp]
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
