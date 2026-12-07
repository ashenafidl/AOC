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
    let map = create_map(input);
    let (x, y) = locate("X", &map);
    format!("{x},{y}")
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
