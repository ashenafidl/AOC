fn is_tree(grid: &[Vec<u8>], x: usize, y: usize) -> bool {
    grid.get(y).and_then(|row| row.get(x)).copied() == Some(1)
}

fn is_tree_at(grid: &[Vec<u8>], x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && is_tree(grid, x as usize, y as usize)
}

fn is_square(x: usize, y: usize, d: usize, grid: &[Vec<u8>]) -> bool {
    is_tree(grid, x, y)
        && is_tree(grid, x + d, y)
        && is_tree(grid, x, y + d)
        && is_tree(grid, x + d, y + d)
}

fn to_grid(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().map(|c| u8::from(c == '#')).collect())
        .collect()
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let grid = to_grid(input);

    let height = grid.len();
    let mut squares = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, &col) in row.iter().enumerate() {
            if col != 1 {
                continue;
            }

            let mut d = 1;
            while x + d < row.len() && y + d < height {
                if is_square(x, y, d, &grid) {
                    squares += 1;
                }
                d += 1;
            }
        }
    }

    squares
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let grid = to_grid(input);

    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &c)| c == 1)
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();

    let mut squares: u64 = 0;

    for &(px, py) in &trees {
        for &(qx, qy) in &trees {
            let (dx, dy) = (qx - px, qy - py);
            if dx <= 0 || dy < 0 {
                continue;
            }

            if is_tree_at(&grid, px - dy, py + dx) && is_tree_at(&grid, qx - dy, qy + dx) {
                squares += 1;
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_1_EXAMPLE_1: &[&str] = &[
        "\
#...#
.....
.....
.....
#...#
",
        "\
.#..#
.....
.....
.#..#
.....
",
        "\
.....
.....
.##..
.##..
.....
",
        "\
#.###
.##.#
##.##
.#.#.
.##.#
",
    ];

    const PART_1_EXAMPLE_2: &[&str] = &[
        "\
#..#
.##.
.##.
#..#
",
        "\
#...#
.....
..#.#
.....
#.#.#
",
        "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
        "\
.##..
.##.#
.....
#.##.
..##.
",
    ];

    #[test]
    fn part1_example_1() {
        for (i, example) in PART_1_EXAMPLE_1.iter().enumerate() {
            assert_eq!(part1(example).to_string(), "1", "example {i} failed");
        }
    }

    #[test]
    fn part1_example_2() {
        for (i, example) in PART_1_EXAMPLE_2.iter().enumerate() {
            assert_eq!(part1(example).to_string(), "2", "example {i} failed");
        }
    }

    #[test]
    fn part1_example_5() {
        assert_eq!(
            part1(
                "\
#.#.#
.....
#.#.#
.....
#.#.#
"
            )
            .to_string(),
            "5",
        );
    }

    #[test]
    fn part1_example_30() {
        assert_eq!(
            part1(
                "\
#####
#####
#####
#####
#####
"
            )
            .to_string(),
            "30",
        );
    }

    const PART_2_EXAMPLE_1: &[&str] = &[
        "\
#...#
.....
.....
.....
#...#
",
        "\
.#...
....#
.....
#....
...#.
",
        "\
..#..
.....
#...#
.....
..#..
",
        "\
....#..
.......
#......
.......
......#
.......
..#....
",
    ];

    const PART_2_EXAMPLE_6: &[&str] = &[
        "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
    ];

    #[test]
    fn part2_example_1() {
        for (i, example) in PART_2_EXAMPLE_1.iter().enumerate() {
            assert_eq!(part2(example).to_string(), "1", "example {i} failed");
        }
    }

    #[test]
    fn part2_example_6() {
        for (i, example) in PART_2_EXAMPLE_6.iter().enumerate() {
            assert_eq!(part2(example).to_string(), "6", "example {i} failed");
        }
    }

    #[test]
    fn part2_example_5() {
        assert_eq!(
            part2(
                "\
#.###
.##.#
##.##
.#.#.
.##.#
"
            )
            .to_string(),
            "5",
        );
    }

    #[test]
    fn part2_example_196() {
        assert_eq!(
            part2(
                "\
#######
#######
#######
#######
#######
#######
#######
"
            )
            .to_string(),
            "196",
        );
    }
}
