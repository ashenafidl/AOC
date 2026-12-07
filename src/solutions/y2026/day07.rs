use std::collections::HashMap;

type Location = String;
type Coord = (i64, i64);

#[derive(Debug)]
enum Instruction {
    At { x: i64, y: i64 },
    Between { first: Location, second: Location },
    Offset { dx: i64, dy: i64, from: Location },
}

fn parse_coords(s: &str) -> Coord {
    let (x, y) = s.split_once(",").unwrap();
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn parse_line(line: &str) -> Option<(Location, Instruction)> {
    let line = line.trim();

    // A is at 10606,13707
    if let Some((name, rest)) = line.split_once(" is at ") {
        let (x, y) = parse_coords(rest);
        return Some((name.to_string(), Instruction::At { x, y }));
    }

    // D is between E and B
    if let Some((name, rest)) = line.split_once(" is between ") {
        let (first, second) = rest.split_once(" and ")?;
        return Some((
            name.to_string(),
            Instruction::Between {
                first: first.to_string(),
                second: second.to_string(),
            },
        ));
    }

    // B is +17,-161 from A
    if let Some((name, rest)) = line.split_once(" is ") {
        let (coords, from) = rest.split_once(" from ")?;
        let (dx, dy) = parse_coords(coords);

        return Some((
            name.to_string(),
            Instruction::Offset {
                dx,
                dy,
                from: from.to_string(),
            },
        ));
    }

    None
}

fn locate(location: &str, map: &HashMap<Location, Instruction>) -> Coord {
    let instruction = &map[location];

    match instruction {
        Instruction::At { x, y } => (*x, *y),
        Instruction::Between { first, second } => {
            let (fx, fy) = locate(first, map);
            let (sx, sy) = locate(second, map);

            ((sx + fx) / 2, (sy + fy) / 2)
        }
        Instruction::Offset { dx, dy, from } => {
            let (fx, fy) = locate(from, &map);

            (fx + dx, fy + dy)
        }
    }
}

fn create_map(input: &str) -> HashMap<Location, Instruction> {
    let mut map: HashMap<Location, Instruction> = HashMap::new();

    for line in input.trim().lines() {
        if let Some((name, instruction)) = parse_line(line) {
            map.insert(name, instruction);
        } else {
            eprintln!("Could not parse line: {line}")
        }
    }

    map
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let map = create_map(input);
    let (x, y) = locate("SHOVEL", &map);
    format!("{x},{y}")
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let (x, y) = solve_linear(input, "X");
    format!("{x},{y}")
}

// Part 2: X is never defined, it only shows up on the right-hand side of rules,
// so we can't "follow" it like in part 1. Instead, treat every rule as an
// equation and solve them all together, like a system of equations in school:
//
//   N is at x,y          ->  N          = x,y
//   N is dx,dy from F    ->  N - F      = dx,dy
//   N is between A and B ->  2N - A - B = 0
//
// x and y are independent, so each row solves both at once: it holds the
// coefficient of every location, followed by the x answer and the y answer.
fn solve_linear(input: &str, target: &str) -> Coord {
    let rules: Vec<(Location, Instruction)> = input.lines().filter_map(parse_line).collect();

    // 1. Give every location (defined or only mentioned) its own column.
    let mut column: HashMap<&str, usize> = HashMap::new();
    for (name, instruction) in &rules {
        let mut names = vec![name.as_str()];
        match instruction {
            Instruction::At { .. } => {}
            Instruction::Offset { from, .. } => names.push(from),
            Instruction::Between { first, second } => names.extend([first.as_str(), second]),
        }
        for name in names {
            let next = column.len();
            column.entry(name).or_insert(next);
        }
    }
    let n = column.len();
    let (x_col, y_col) = (n, n + 1);

    // 2. Turn each rule into one row: [coefficients..., x answer, y answer].
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (name, instruction) in &rules {
        let mut row = vec![0.0; n + 2];
        match instruction {
            Instruction::At { x, y } => {
                row[column[name.as_str()]] += 1.0;
                row[x_col] = *x as f64;
                row[y_col] = *y as f64;
            }
            Instruction::Offset { dx, dy, from } => {
                row[column[name.as_str()]] += 1.0;
                row[column[from.as_str()]] -= 1.0;
                row[x_col] = *dx as f64;
                row[y_col] = *dy as f64;
            }
            Instruction::Between { first, second } => {
                row[column[name.as_str()]] += 2.0;
                row[column[first.as_str()]] -= 1.0;
                row[column[second.as_str()]] -= 1.0;
            }
        }
        rows.push(row);
    }

    // 3. Gaussian elimination. For each column, pick a row that has it, scale
    //    that row so the column is 1, then subtract it from every other row so
    //    the column becomes 0 everywhere else. At the end, the row that "owns" a
    //    column reads: 1 * location = x answer, y answer.
    let mut owner_row: Vec<Option<usize>> = vec![None; n];
    let mut next_row = 0;
    for col in 0..n {
        // Use the row with the biggest value in this column (keeps floats accurate).
        let Some(best) = (next_row..rows.len())
            .max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs()))
        else {
            break; // every row is used up
        };
        if rows[best][col].abs() < 1e-9 {
            continue; // nothing pins this location down
        }
        rows.swap(next_row, best);

        let scale = rows[next_row][col];
        for value in rows[next_row].iter_mut() {
            *value /= scale;
        }

        let pivot = rows[next_row].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let factor = row[col];
            if i == next_row || factor.abs() < 1e-12 {
                continue;
            }
            for c in 0..n + 2 {
                row[c] -= factor * pivot[c];
            }
        }

        owner_row[col] = Some(next_row);
        next_row += 1;
    }

    // 4. Read the answer from the row that owns the target's column.
    let row = owner_row[column[target]].expect("the target's location can't be determined");
    (
        rows[row][x_col].round() as i64,
        rows[row][y_col].round() as i64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "10185,13797");
    }
}
