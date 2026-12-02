fn answer(program: String) -> usize {
    let mut total = 0;
    let mut prev = 0;
    for next in program.trim().bytes() {
        let next = b"roygbv".iter().position(|&b| b == next).unwrap();
        let distance = 6 + next - prev;
        total += if distance > 6 { distance - 6 } else { distance };
        prev = next % 6;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(16, answer("obbvb".to_string()));
        assert_eq!(30, answer("vbgyor".to_string()));
        assert_eq!(35, answer("vvvvvv".to_string()));
    }
}

fn main() {
    println!(
        "{}",
        answer(std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
