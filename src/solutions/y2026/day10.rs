use std::collections::VecDeque;

type TileCoord = (usize, usize);

const D_ROW: [i8; 4] = [-1, 0, 1, 0];
const D_COL: [i8; 4] = [0, 1, 0, -1];

fn find_all(grid: &Vec<Vec<char>>, target: char) -> Vec<TileCoord> {
    let mut positions = Vec::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == target {
                positions.push((r, c));
            }
        }
    }

    positions
}

fn is_valid(
    grid: &Vec<Vec<char>>,
    dist: &Vec<Vec<Option<usize>>>,
    row: isize,
    col: isize,
    rows: usize,
    cols: usize,
) -> bool {
    // Tile outside the grid
    if row < 0 || col < 0 || row >= rows as isize || col >= cols as isize {
        return false;
    }

    // Crystal
    if grid[row as usize][col as usize] == '#' {
        return false;
    }

    // Already visited
    if !dist[row as usize][col as usize].is_none() {
        return false;
    }

    true
}

fn bfs(
    grid: &Vec<Vec<char>>,
    mut dist: Vec<Vec<Option<usize>>>,
    start: TileCoord,
    rows: usize,
    cols: usize,
) -> usize {
    let mut queue: VecDeque<TileCoord> = VecDeque::new();

    queue.push_back(start);

    let (row, col) = start;
    dist[row][col] = Some(0);

    while queue.len() > 0 {
        let tile = queue.pop_front().unwrap();
        let (x, y) = tile;

        let parent = grid[x][y];
        let parent_dist = dist[x][y].unwrap();

        if parent == 'S' {
            return parent_dist;
        }

        for i in 0..4 {
            let dx = x as isize + D_ROW[i] as isize;
            let dy = y as isize + D_COL[i] as isize;

            if is_valid(&grid, &dist, dx, dy, rows, cols) {
                queue.push_back((dx as usize, dy as usize));
                dist[dx as usize][dy as usize] = Some(parent_dist + 1);
            }
        }
    }

    0
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let regions: Vec<&str> = input.split("\n\n").collect();

    let mut total = 1;

    for region in regions {
        let grid: Vec<Vec<char>> = region.lines().map(|line| line.chars().collect()).collect();

        let rows = grid.len();
        let cols = grid[0].len();

        let mut robot_total = 0;

        for robot in find_all(&grid, '@') {
            let dist: Vec<Vec<Option<usize>>> = vec![vec![None; cols]; rows];
            let steps = bfs(&grid, dist, robot, rows, cols);

            robot_total += steps;

            println!("{}, for {:?}", steps, robot);
        }

        total *= robot_total;
        println!("====")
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

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "48384");
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
