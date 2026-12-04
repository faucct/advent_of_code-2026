fn answer(input: String) -> usize {
    let mut answer = 0;
    for barcode in input.trim().lines() {
        let mut sequence = vec![0; barcode.len()];
        answer += (1..barcode.len())
            .find(|&len| {
                sequence[..len].fill(0);
                barcode.bytes().enumerate().all(|(i, b)| {
                    let sequence = &mut sequence[i % len];
                    if b != b'?' {
                        if *sequence != 0 && *sequence != b {
                            return false;
                        }
                        *sequence = b;
                    }
                    true
                })
            })
            .unwrap_or(barcode.len());
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            16,
            answer(
                "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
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
