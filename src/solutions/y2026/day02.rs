use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn index_of(c: char) -> usize {
    WAYPOINTS
        .iter()
        .position(|&x| x == c)
        .expect("Invalid waypoint")
}

fn distance(from: usize, to: char) -> usize {
    let next_index = index_of(to);

    let increment;

    if next_index < from {
        increment = (6 - from) + next_index
    } else if next_index - from == 0 {
        increment = 6
    } else {
        increment = next_index - from
    }

    increment
}

fn get_max_distance_point(pos: char, points: Vec<char>) -> (char, usize) {
    let mut res = (points[0], distance(index_of(pos), points[0]));

    for p in points {
        let distance = distance(index_of(pos), p);

        if distance > res.1 {
            res = (p, distance)
        }
    }

    res
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut pos = 0;
    let mut increments: Vec<usize> = Vec::new();

    for c in input.trim().chars() {
        let next_index = index_of(c);

        increments.push(distance(pos, c));
        pos = next_index
    }

    increments.iter().sum::<usize>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let mut map: HashMap<char, u32> = HashMap::with_capacity(input.len() / 8);

    for c in input.trim().chars() {
        let count = map.entry(c).or_insert(0);
        *count += 1;
    }

    let mut total_distance = 0;
    let mut pos = 'r';
    while map.keys().len() > 0 {
        let (c, d) = get_max_distance_point(pos, map.keys().copied().collect());
        pos = c;
        total_distance += d;

        let count = map.entry(c).or_insert(0);
        *count -= 1;
        if *count == 0 {
            map.remove(&c);
        }
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_0: &str = "obbvb";
    const EXAMPLE_1: &str = "roygbv";
    const EXAMPLE_2: &str = "vbgyor";
    const EXAMPLE_3: &str = "vvvvvv";
    const EXAMPLE_4: &str = "rybryb";
    const EXAMPLE_5: &str = "vrvbvg";
    const EXAMPLE_6: &str = "groovyyoyo";
    const EXAMPLE_7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example_0() {
        assert_eq!(part1(EXAMPLE_0).to_string(), "16");
    }

    #[test]
    fn part1_example_1() {
        assert_eq!(part1(EXAMPLE_1).to_string(), "11");
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1(EXAMPLE_2).to_string(), "30");
    }

    #[test]
    fn part1_example_3() {
        assert_eq!(part1(EXAMPLE_3).to_string(), "35");
    }

    #[test]
    fn part2_example_0() {
        assert_eq!(part2(EXAMPLE_4).to_string(), "32");
    }

    #[test]
    fn part2_example_1() {
        assert_eq!(part2(EXAMPLE_5).to_string(), "33");
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2(EXAMPLE_6).to_string(), "55");
    }

    #[test]
    fn part2_example_3() {
        assert_eq!(part2(EXAMPLE_7).to_string(), "103");
    }
}
