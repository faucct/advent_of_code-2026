use std::collections::HashMap;

fn answer(input: String) -> (i32, i32) {
    struct Location<'s> {
        instruction: &'s str,
        coordinates: std::cell::Cell<Option<(i32, i32)>>,
    }
    fn rec<'s>(locations: &HashMap<&'s str, Location>, location: &'s str) -> (i32, i32) {
        let location = &locations[location];
        if let Some(coordinates) = location.coordinates.get() {
            return coordinates;
        }
        let coordinates = if let Some(coordinates) = location.instruction.strip_prefix("at ") {
            let (x, y) = coordinates.split_once(",").unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        } else if let Some((coordinates, from)) = location.instruction.split_once(" from ") {
            let (x, y) = coordinates.split_once(",").unwrap();
            let from = rec(locations, from);
            let (sign, x) = x.split_at(1);
            let x = if sign == "+" { 1 } else { -1 } * x.parse::<i32>().unwrap();
            let (sign, y) = y.split_at(1);
            let y = if sign == "+" { 1 } else { -1 } * y.parse::<i32>().unwrap();
            (from.0 + x, from.1 + y)
        } else if let Some(instruction) = location.instruction.strip_prefix("between ") {
            let instruction = instruction.split_once(" and ").unwrap();
            let instruction =
                [instruction.0, instruction.1].map(|location| rec(locations, location));
            (
                instruction[0].0.midpoint(instruction[1].0),
                instruction[0].1.midpoint(instruction[1].1),
            )
        } else {
            panic!()
        };
        location.coordinates.set(Some(coordinates));
        coordinates
    }

    let mut locations = HashMap::new();
    for instruction in input.trim().lines() {
        let (location, instruction) = instruction.split_once(" is ").unwrap();
        locations.insert(
            location,
            Location {
                instruction,
                coordinates: Default::default(),
            },
        );
    }
    rec(&locations, "SHOVEL")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            (10185, 13797),
            answer(
                "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
                .to_string()
            )
        );
    }
}

fn main() {
    println!(
        "{:?}",
        answer(std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
