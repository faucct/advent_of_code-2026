fn answer(mut barcode: String) -> usize {
    barcode.retain(|c| !c.is_whitespace());
    let mut sequence = vec![0; barcode.len()];
    (1..barcode.len())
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
        .unwrap_or(barcode.len())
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
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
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
