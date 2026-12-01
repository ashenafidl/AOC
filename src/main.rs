use std::{fs, process::ExitCode};

use aoc::{runner, solutions};

const USAGE: &str = "\
Usage:
  cargo run --release -- <year> [day]   run one day, or every day of a year
  cargo run -- new <year> <day>         scaffold a solution and fetch its input
  cargo run -- fetch <year> <day>       download the input only
  cargo run -- list                     list implemented days

Input download needs your adventofcode.com session cookie in AOC_SESSION
or in a .aoc-session file at the repo root.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let result = match args.as_slice() {
        ["new", y, d] => parse(y, d).and_then(|(y, d)| runner::scaffold(y, d)),
        ["fetch", y, d] => parse(y, d).and_then(|(y, d)| runner::fetch_input(y, d)),
        ["list"] => {
            for (y, d) in solutions::DAYS {
                println!("{y} day {d:02}");
            }
            Ok(())
        }
        [y, d] => parse(y, d).and_then(|(y, d)| solve(y, d)),
        [y] => y
            .parse::<u16>()
            .map_err(|_| format!("invalid year: {y}"))
            .and_then(solve_year),
        _ => Err(USAGE.to_string()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Accepts `2026 1` as well as `y2026 day01` (module/file names, used by the VS Code debug config).
fn parse(year: &str, day: &str) -> Result<(u16, u8), String> {
    let y = year
        .trim_start_matches('y')
        .parse()
        .map_err(|_| format!("invalid year: {year}"))?;
    let d = day
        .trim_start_matches("day")
        .parse()
        .ok()
        .filter(|d| (1..=25).contains(d))
        .ok_or(format!("invalid day: {day}"))?;
    Ok((y, d))
}

fn solve(year: u16, day: u8) -> Result<(), String> {
    let path = runner::input_path(year, day);
    let input =
        fs::read_to_string(&path).map_err(|_| format!("input not found: {}", path.display()))?;
    let out = solutions::dispatch(year, day, &input).ok_or(format!(
        "no solution for {year} day {day:02} (try `cargo run -- new {year} {day}`)"
    ))?;
    println!("{year} day {day:02}");
    println!("  Part 1: {:<20} ({:.3?})", out.part1, out.time1);
    println!("  Part 2: {:<20} ({:.3?})", out.part2, out.time2);
    Ok(())
}

fn solve_year(year: u16) -> Result<(), String> {
    let days: Vec<u8> = solutions::DAYS
        .iter()
        .filter(|(y, _)| *y == year)
        .map(|&(_, d)| d)
        .collect();
    if days.is_empty() {
        return Err(format!("no solutions for {year}"));
    }
    for d in days {
        if let Err(e) = solve(year, d) {
            eprintln!("{e}");
        }
    }
    Ok(())
}
