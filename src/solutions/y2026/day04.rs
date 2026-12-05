use std::collections::{HashMap, hash_map::Entry};

fn min_pattern_length(line: &str) -> Option<usize> {
    let chars: Vec<char> = line.trim().chars().collect();
    let n = chars.len();

    for k in 1..=n {
        let mut slot: HashMap<usize, char> = HashMap::new();
        let mut ok = true;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }

            let j = i % k;

            match slot.entry(j) {
                Entry::Occupied(existing) => {
                    if *existing.get() != ch {
                        ok = false;
                        break;
                    }
                }
                Entry::Vacant(vacant) => {
                    vacant.insert(ch);
                }
            }
        }

        if ok {
            return Some(k);
        }
    }

    None
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    input
        .lines()
        .into_iter()
        .map(|line| min_pattern_length(line).unwrap())
        .sum::<usize>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    min_pattern_length(&input.lines().collect::<String>()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "16");
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(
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
            )
            .to_string(),
            "16"
        );
    }
}
