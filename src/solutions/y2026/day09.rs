// index 0 = up, 1 = down, 2 = left, 3 = right.
const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn mask_of(c: char) -> Option<u8> {
    match c {
        '|' => Some(0b0011), // up + down
        '-' => Some(0b1100), // left + right
        'F' => Some(0b1010), // down + right
        '7' => Some(0b0110), // down + left
        'L' => Some(0b1001), // up + right
        'J' => Some(0b0101), // up + left
        _ => None,
    }
}

fn char_of(mask: u8) -> Option<char> {
    match mask {
        0b0011 => Some('|'),
        0b1100 => Some('-'),
        0b1010 => Some('F'),
        0b0110 => Some('7'),
        0b1001 => Some('L'),
        0b0101 => Some('J'),
        _ => None,
    }
}

fn base_cost(c: char) -> u64 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let rows = grid.len() as i32;
    let cols = grid[0].len() as i32;

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                // Not damaged
                if grid[r as usize][c as usize] != '.' {
                    continue;
                }

                let mut required: u8 = 0;
                let mut possible: u8 = 0;

                for (i, &(dr, dc)) in DIRS.iter().enumerate() {
                    let nr = r + dr;
                    let nc = c + dc;

                    // Off grid
                    if nr < 0 || nc < 0 || nr >= rows || nc >= cols {
                        continue;
                    }

                    let neighbor = grid[nr as usize][nc as usize];

                    if neighbor == '.' {
                        possible |= 1 << i;
                    } else if let Some(m) = mask_of(neighbor) {
                        if m & (1 << (i ^ 1)) != 0 {
                            required |= 1 << i;
                            possible |= 1 << i;
                        }
                    }
                }

                let new_mask = if required.count_ones() == 2 {
                    Some(required)
                } else if possible.count_ones() == 2 {
                    Some(possible)
                } else {
                    None
                };

                if let Some(mask) = new_mask {
                    if let Some(ch) = char_of(mask) {
                        grid[r as usize][c as usize] = ch;
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    let mut total: u64 = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            let base = base_cost(ch);
            if base > 0 {
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }

    total
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE_2: &str = "\
F-7
|#|
L-J
";

    const EXAMPLE_3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1).to_string(), "290521");
        assert_eq!(part1(EXAMPLE_2).to_string(), "50104");
        assert_eq!(part1(EXAMPLE_3).to_string(), "1853455");
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_1).to_string(), "");
    }
}
