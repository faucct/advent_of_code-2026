use std::collections::HashMap;

use symplex::{context::Context, solvers::linsolve};

fn answer(location: &'static str, input: String) -> (i32, i32) {
    let [xs, ys] = [0, 1].map(|i| {
        let ctx = Context::new();
        let mut equations = Vec::new();
        let mut variables = HashMap::new();
        for instruction in input.trim().lines() {
            let (location, instruction) = instruction.split_once(" is ").unwrap();
            let location = variables
                .entry(location)
                .or_insert_with(|| ctx.symbol(location))
                .clone();
            if let Some(coordinates) = instruction.strip_prefix("at ") {
                let (x, y) = coordinates.split_once(",").unwrap();
                let coordinates = [x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()];
                equations.push(&location - coordinates[i]);
            } else if let Some((coordinates, from)) = instruction.split_once(" from ") {
                let (x, y) = coordinates.split_once(",").unwrap();
                let (sign, x) = x.split_at(1);
                let x = if sign == "+" { 1 } else { -1 } * x.parse::<i64>().unwrap();
                let (sign, y) = y.split_at(1);
                let y = if sign == "+" { 1 } else { -1 } * y.parse::<i64>().unwrap();
                let from = variables
                    .entry(from)
                    .or_insert_with(|| ctx.symbol(from))
                    .clone();
                let coordinates = [x, y];
                equations.push(&location - &from - coordinates[i]);
            } else if let Some(instruction) = instruction.strip_prefix("between ") {
                let (a, b) = instruction.split_once(" and ").unwrap();
                let a = variables.entry(a).or_insert_with(|| ctx.symbol(a)).clone();
                let b = variables.entry(b).or_insert_with(|| ctx.symbol(b)).clone();
                equations.push(location * 2 - &a - &b);
            } else {
                panic!()
            }
        }
        let location = ctx.symbol(location);
        linsolve(&equations, &variables.values().cloned().collect::<Vec<_>>())
            .unwrap()
            .get(&location)
            .unwrap()
            .eval_f64()
            .unwrap() as i32
    });
    (xs, ys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            (10185, 13797),
            answer(
                "SHOVEL",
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
        answer("X", std::io::read_to_string(std::io::stdin()).unwrap())
    );
}
