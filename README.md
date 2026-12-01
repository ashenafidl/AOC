# Advent of Code Solutions

Rust solutions from 2026 onward. Earlier years (2024–2025, Python) are archived in [`python/`](python/).

## Setup

Requires a recent stable Rust toolchain (edition 2024) and `curl` for input downloads.

To let the tool download inputs, put your adventofcode.com `session` cookie in
`AOC_SESSION` or in a `.aoc-session` file at the repo root (it is git-ignored).

## Usage

```bash
cargo run -- new 2026 1            # create src/solutions/y2026/day01.rs + fetch inputs/2026/day01.txt
cargo run --release -- 2026 1      # run one day
cargo run --release -- 2026        # run every implemented day of a year
cargo run -- fetch 2026 1          # download an input only
cargo run -- list                  # list implemented days
cargo test y2026::day01            # run a day's example tests
```

## Layout

```
src/
  main.rs                  CLI
  runner.rs                timing, input download, scaffolding template
  solutions/yYYYY/dayDD.rs one file per puzzle
inputs/YYYY/dayDD.txt      puzzle inputs (git-ignored)
python/                    archived 2024–2025 Python solutions
```

Each day exposes `pub fn part1(input: &str) -> impl Display` and `part2`. `new` adds the
`pub mod` lines to `solutions/mod.rs` and `solutions/yYYYY/mod.rs` (so rust-analyzer sees
the file), and `build.rs` generates the runner's `(year, day)` dispatch table. If you create a
day file by hand, add its `pub mod dayDD;` line yourself.

## Archived Python solutions

```bash
cd python
pip install -r requirements.txt
python main.py 2025 4
```
