use std::collections::HashMap;

fn create_sorted_vec(input: &str, asc: bool) -> Vec<(u32, u32)> {
    let mut map: HashMap<u32, u32> = HashMap::with_capacity(input.len() / 8);

    for id in input.lines().filter(|line| !line.is_empty()) {
        let count = map.entry(id.parse::<u32>().unwrap()).or_insert(0);
        *count += 1;
    }

    let mut by_value: Vec<_> = map.into_iter().collect();
    by_value.sort_unstable_by(|a, b| if asc { a.1.cmp(&b.1) } else { b.1.cmp(&a.1) });

    by_value
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let sorted = create_sorted_vec(input, false);

    let mut res = 1u64;
    for (k, _) in sorted.iter().take(3) {
        res *= *k as u64;
    }

    res
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let sorted = create_sorted_vec(input, true);

    let mut res = 1u64;
    for (k, _) in sorted.iter().take(3) {
        res *= *k as u64;
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "193050");
    }
}
