use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn parse_button(input: &str) -> Option<Button> {
    let inner = input.strip_prefix('[')?.strip_suffix(']')?;

    if let Some(number) = inner.strip_prefix('*').and_then(|n| n.parse().ok()) {
        return Some(Button::Multiply(number));
    }

    if let Some(number) = inner.strip_prefix('/').and_then(|n| n.parse().ok()) {
        return Some(Button::Divide(number));
    }

    if let Some((from, to)) = inner.split_once("->") {
        let from = from.parse::<u32>().ok()?;
        let to = to.parse::<u32>().ok()?;

        return Some(Button::Replace(from, to));
    }

    match inner {
        "oct" => Some(Button::Octal),
        "bksp" => Some(Button::Backspace),
        _ => inner.parse::<u32>().ok().map(Button::Append),
    }
}

fn get_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .filter_map(|b| {
            let parsed = parse_button(b);
            if parsed.is_none() {
                eprintln!("{b}: invalid")
            }
            parsed
        })
        .collect()
}

fn digits(n: u64) -> u32 {
    n.checked_ilog10().map_or(1, |d| d + 1)
}

fn press_button(val: u64, button: Button, max_digits: Option<u32>) -> u64 {
    let new_val = match button {
        Button::Append(n) => {
            let n = u64::from(n);
            val * 10u64.pow(digits(n)) + n
        }
        Button::Multiply(n) => val * u64::from(n),
        Button::Divide(n) => val / u64::from(n),
        Button::Replace(from, to) => val
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Button::Octal => format!("{val:o}").parse().unwrap(),
        Button::Backspace => val / 10,
    };

    match max_digits {
        Some(max) if digits(new_val) > max => val,
        _ => new_val,
    }
}

fn reachable_sum(buttons: &[Button], max_presses: Option<usize>, max_digits: Option<u32>) -> u64 {
    let mut seen = HashSet::new();
    let mut frontier = vec![0u64];
    let mut presses = 0;

    while !frontier.is_empty() && max_presses.map_or(true, |max| presses < max) {
        let mut next = Vec::new();

        for &val in &frontier {
            for &button in buttons {
                let new_val = press_button(val, button, max_digits);
                if seen.insert(new_val) {
                    next.push(new_val);
                }
            }
        }

        frontier = next;
        presses += 1;
    }

    seen.iter().sum()
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let buttons = get_buttons(&input);
    reachable_sum(&buttons, Some(3), None)
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let buttons = get_buttons(&input);
    reachable_sum(&buttons, None, Some(4))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "4268");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "35332647");
    }
}
