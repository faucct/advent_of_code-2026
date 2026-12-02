fn answer(program: String) -> usize {
    let mut total = 0;
    let mut instructions = [true; 6];
    instructions[0] = false;
    for instruction in program.trim().bytes() {
        let instruction = b"roygbv".iter().position(|&b| b == instruction).unwrap();
        if !std::mem::take(&mut instructions[instruction]) {
            total += 6;
        }
    }
    instructions[0] = true;
    let mut prev = 6;
    for (i, &instruction) in instructions.iter().enumerate().rev() {
        if !instruction {
            total += 6 + i - prev;
            prev = i;
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(32, answer("rybryb".to_string()));
        assert_eq!(33, answer("vrvbvg".to_string()));
        assert_eq!(55, answer("groovyyoyo".to_string()));
        assert_eq!(103, answer("roygbvroygbvroygbv".to_string()));
    }
}

fn main() {
    println!(
        "{}",
        answer(std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
