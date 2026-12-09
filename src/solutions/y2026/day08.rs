fn block_index(offset: u64) -> u64 {
    let mut k = ((1 + (1 + 8 * offset as u128).isqrt()) / 2) as u64;
    while k * (k - 1) / 2 > offset {
        k -= 1;
    }

    while (k + 1) * k / 2 <= offset {
        k += 1;
    }

    k
}

fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let n = seed.len() as u64;
    while p >= n {
        let m = p - n;
        let k = block_index(m);
        let o = m - k * (k - 1) / 2;
        p = 2 * k - 2 - o;
    }
    seed[p as usize]
}

fn get_params(input: &str) -> (&str, u64, u64) {
    let mut lines = input.lines();

    let seed = lines.next().unwrap().split_once("Seed: ").unwrap().1.trim();
    let start: u64 = lines
        .next()
        .unwrap()
        .split_once("Password start: ")
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap();
    let length: u64 = lines
        .next()
        .unwrap()
        .split_once("Password length: ")
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap();

    (seed, start, length)
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let (seed, start, length) = get_params(input);

    let seed = seed.as_bytes();
    (start - 1..start - 1 + length)
        .map(|p| char_at(seed, p) as char)
        .collect::<String>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let offset: u64 = 100_000_000_000_000;

    let (seed, start, length) = get_params(input);
    let first = start + offset - 1;

    let seed = seed.as_bytes();
    (first..first + length)
        .map(|p| char_at(seed, p) as char)
        .collect::<String>()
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
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "edebcaac");
    }
}
