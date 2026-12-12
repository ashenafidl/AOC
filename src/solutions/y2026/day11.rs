#[derive(Debug)]
enum Condition {
    Less { n: i128 },
    More { n: i128 },
}
#[derive(Debug)]
enum Instruction {
    Add { x: i128 },
    Sub { x: i128 },
}

#[derive(Debug)]
struct Step {
    instruction: Instruction,
    condition: Option<Condition>,
}

fn parse_number(n: &str) -> i128 {
    n.parse::<i128>().unwrap()
}

fn parse_condition(text: &str) -> Result<Condition, String> {
    let tokens: Vec<&str> = text.split_whitespace().collect();

    match tokens.as_slice() {
        ["acc", "<", n] => Ok(Condition::Less { n: parse_number(n) }),
        ["acc", ">", n] => Ok(Condition::More { n: parse_number(n) }),
        _ => Err(format!("invalid condition: {text}")),
    }
}

fn parse_step(line: &str) -> Result<Step, String> {
    let (assignment, condition) = match line.split_once(" if ") {
        Some((left, right)) => (left.trim(), Some(parse_condition(right.trim())?)),
        None => (line, None),
    };

    let rhs = assignment
        .split_once(" = ")
        .ok_or_else(|| format!("missing '=' in: {line}"))?
        .1
        .trim();

    let tokens: Vec<&str> = rhs.split_whitespace().collect();

    let instruction = match tokens.as_slice() {
        ["acc", "+", x] => Instruction::Add { x: parse_number(x) },
        [x, "-", "acc"] => Instruction::Sub { x: parse_number(x) },
        _ => return Err(format!("invalid instruction: {rhs}")),
    };

    Ok(Step {
        instruction,
        condition,
    })
}

fn condition_holds(acc: i128, condition: &Condition) -> bool {
    match condition {
        Condition::Less { n } => acc < *n,
        Condition::More { n } => acc > *n,
    }
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut acc = 2026;

    let steps: Result<Vec<Step>, String> = input.lines().map(parse_step).collect();

    for step in steps.unwrap() {
        let should_run = step
            .condition
            .as_ref()
            .map_or(true, |c| condition_holds(acc, c));

        if should_run {
            acc = match step.instruction {
                Instruction::Add { x } => acc + x,
                Instruction::Sub { x } => x - acc,
            }
        }
    }

    acc
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "3545");
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
