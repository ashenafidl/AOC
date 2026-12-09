fn get_password(
    seed: &str,
    start: usize,
    length: usize,
    step: usize,
    required_length: usize,
) -> String {
    if seed.len() >= required_length {
        return seed[start - 1..required_length - 1].to_string();
    }

    let reversed_part: String = seed[step - 1..step - 1 + step].chars().rev().collect();

    let new_seed = seed.to_string() + &reversed_part;

    get_password(&new_seed, start, length, step + 1, required_length)
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let lines: Vec<&str> = input.lines().collect();

    let (_, seed) = lines[0].split_once("Seed: ").unwrap();

    let (_, start) = lines[1].split_once("Password start: ").unwrap();
    let start: usize = start.trim().parse().unwrap();

    let (_, length) = lines[2].split_once("Password length: ").unwrap();
    let length: usize = length.trim().parse().unwrap();

    let required_length = start + length;

    get_password(seed, start, length, 1, required_length)
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "dceacbed");
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
