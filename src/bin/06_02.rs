fn answer(coordinates: [(i32, i32); 3], start: i32, input: String) -> (i32, i32) {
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
    let angle_ids: [i32; 4] = undirectional
        .iter()
        .filter_map(|(&id, ids)| if ids.len() == 2 { Some(id) } else { None })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let id_distances = |id: i32| -> HashMap<i32, i32> {
        let mut distances = HashMap::with_capacity(undirectional.len());
        let mut queue = std::collections::VecDeque::with_capacity(undirectional.len());
        queue.push_back(id);
        let mut epoch = 1;
        let mut path = 0;
        while let Some(id) = queue.pop_front() {
            distances.entry(id).or_insert_with(|| {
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
        distances
    };
    let triangulate = |distances: &HashMap<i32, i32>| -> Vec<(i32, i32)> {
        let mut triangulation = HashMap::with_capacity(undirectional.len());
        for (id, coordinates) in (1..).zip(coordinates) {
            let radius = distances[&id];
            if radius == 0 {
                return vec![coordinates];
            }
            for (x, y) in (1..radius)
                .flat_map(|x| {
                    let y = radius - x;
                    [(-x, -y), (-x, y), (x, -y), (x, y)]
                })
                .chain([(-radius, 0), (0, -radius), (0, radius), (radius, 0)])
            {
                *triangulation
                    .entry((coordinates.0 + x, coordinates.1 + y))
                    .or_insert(0) += 1;
            }
        }
        triangulation
            .into_iter()
            .filter_map(|(coordinates, count)| if count == 3 { Some(coordinates) } else { None })
            .collect()
    };
    let start_distances = id_distances(start);
    let side = angle_ids
        .map(|id| start_distances[&id])
        .into_iter()
        .sum::<i32>()
        / 4;
    let angle_triangulation = angle_ids.map(|id| triangulate(&id_distances(id)));
    let [angle_coordinates] = {
        let angle_triangulation = &angle_triangulation;
        angle_triangulation[0]
            .iter()
            .flat_map(move |&a| {
                angle_triangulation[1].iter().flat_map(move |&b| {
                    angle_triangulation[2].iter().flat_map(move |&c| {
                        angle_triangulation[3].iter().filter_map(move |&d| {
                            let mut angles = [a, b, c, d];
                            angles.sort_unstable();
                            let xs = [a.0, b.0, c.0, d.0];
                            let ys = [a.1, b.1, c.1, d.1];
                            let min_x = xs.into_iter().min().unwrap();
                            let max_x = xs.into_iter().max().unwrap();
                            let min_y = ys.into_iter().min().unwrap();
                            let max_y = ys.into_iter().max().unwrap();
                            if max_x - min_x == side
                                && max_y - min_y == side
                                && angles
                                    == [
                                        (min_x, min_y),
                                        (min_x, max_y),
                                        (max_x, min_y),
                                        (max_x, max_y),
                                    ]
                            {
                                Some([a, b, c, d])
                            } else {
                                None
                            }
                        })
                    })
                })
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    };
    let angle_distance = angle_ids.map(|id| start_distances[&id]);
    let [coordinates] = triangulate(&start_distances)
        .into_iter()
        .filter(|coordinates| {
            angle_coordinates.map(|angle| {
                (angle.0.abs_diff(coordinates.0) + angle.1.abs_diff(coordinates.1)) as i32
            }) == angle_distance
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    coordinates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            (12, 22),
            answer(
                [(11, 20), (10, 22), (12, 20)],
                7,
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
        "{:?}",
        answer(
            [(47, 30), (29, 59), (56, 35)],
            2026,
            std::io::read_to_string(std::io::stdin()).unwrap()
        )
    );
}
