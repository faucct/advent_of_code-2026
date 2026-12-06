fn answer(input: String) -> i32 {
    use std::collections::HashMap;
    let mut undirectional = std::collections::HashMap::new();
    for line in input.lines() {
        let (first, other) = line.split_once("-").unwrap();
        let first: i32 = first.parse().unwrap();
        for other in other.split(",") {
            let other: i32 = other.parse().unwrap();
            undirectional.entry(first).or_insert(vec![]).push(other);
            undirectional.entry(other).or_insert(vec![]).push(first);
        }
    }
    let mut visited = HashMap::with_capacity(undirectional.len());
    let mut queue = std::collections::VecDeque::with_capacity(undirectional.len());
    let start = *undirectional
        .iter()
        .find(|(_, other)| other.len() == 2)
        .unwrap()
        .0;
    queue.push_back(start);
    let mut epoch = 1;
    let mut path = 0;
    while let Some(id) = queue.pop_front() {
        visited.entry(id).or_insert_with(|| {
            for &id in &undirectional[&id] {
                queue.push_back(id);
            }
            path
        });
        epoch -= 1;
        if epoch == 0 {
            epoch = queue.len();
            path += 1;
        }
    }
    let end = visited.iter().max_by_key(|(_, path)| **path).unwrap();
    let mut id = *end.0;
    let middle = end.1 / 2;
    path -= 2;
    while path != middle {
        path -= 1;
        id = *undirectional[&id]
            .iter()
            .filter(|&id| visited[id] == path)
            .max_by_key(|&id| undirectional[id].len())
            .unwrap();
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            6,
            answer(
                "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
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
