fn answer(item: i64, input: String) -> usize {
    let mut prev = vec![item..=item];
    let mut next = vec![];
    for line in input.trim().lines().rev() {
        let instruction = line.trim_prefix("acc = ");
        if let Some((instruction, lesser)) = instruction.split_once(" if acc < ") {
            let lesser = lesser.parse::<i64>().unwrap();
            for range in &prev {
                let range = lesser.max(*range.start())..=*range.end();
                if !range.is_empty() {
                    next.push(range);
                }
            }
            if let Some(add) = instruction.strip_prefix("acc + ") {
                let add = add.parse::<i64>().unwrap();
                for range in &mut prev {
                    *range = range.start() - add..=range.end() - add;
                }
            } else if let Some(sub) = instruction.strip_suffix(" - acc") {
                let sub = sub.parse::<i64>().unwrap();
                for range in &mut prev {
                    *range = sub - *range.end()..=sub - *range.start();
                }
            } else {
                panic!();
            }
            for range in prev.drain(..) {
                let range = *range.start()..=(lesser - 1).min(*range.end());
                if !range.is_empty() {
                    next.push(range);
                }
            }
        } else if let Some((instruction, greater)) = instruction.split_once(" if acc > ") {
            let greater = greater.parse::<i64>().unwrap();
            for range in &prev {
                let range = *range.start()..=greater.min(*range.end());
                if !range.is_empty() {
                    next.push(range);
                }
            }
            if let Some(add) = instruction.strip_prefix("acc + ") {
                let add = add.parse::<i64>().unwrap();
                for range in &mut prev {
                    *range = range.start() - add..=range.end() - add;
                }
            } else if let Some(sub) = instruction.strip_suffix(" - acc") {
                let sub = sub.parse::<i64>().unwrap();
                for range in &mut prev {
                    *range = sub - *range.end()..=sub - *range.start();
                }
            } else {
                panic!();
            }
            for range in prev.drain(..) {
                let range = (greater + 1).max(*range.start())..=*range.end();
                if !range.is_empty() {
                    next.push(range);
                }
            }
        } else {
            for range in prev.drain(..) {
                let range = if let Some(add) = instruction.strip_prefix("acc + ") {
                    let add = add.parse::<i64>().unwrap();
                    range.start() - add..=range.end() - add
                } else if let Some(sub) = instruction.strip_suffix(" - acc") {
                    let sub = sub.parse::<i64>().unwrap();
                    sub - *range.end()..=sub - *range.start()
                } else {
                    panic!();
                };
                next.push(range);
            }
        };
        next.sort_unstable_by_key(|range| *range.start());
        for next in next.drain(..) {
            if let Some(last) = prev.last_mut() {
                if *next.start() <= *last.end() + 1 {
                    *last = *last.start()..=*next.end();
                } else {
                    prev.push(next);
                }
            } else {
                prev.push(next);
            }
        }
    }
    prev.into_iter().flatten().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            40,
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
