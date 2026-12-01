use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

pub struct Output {
    pub part1: String,
    pub part2: String,
    pub time1: Duration,
    pub time2: Duration,
}

/// Times both parts. Solutions may return any `Display` type (which may borrow
/// from the input), so the generated dispatch stringifies them via closures.
pub fn run(input: &str, part1: impl Fn(&str) -> String, part2: impl Fn(&str) -> String) -> Output {
    let t = Instant::now();
    let p1 = part1(input);
    let time1 = t.elapsed();
    let t = Instant::now();
    let p2 = part2(input);
    let time2 = t.elapsed();
    Output {
        part1: p1,
        part2: p2,
        time1,
        time2,
    }
}

pub fn input_path(year: u16, day: u8) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("inputs/{year}/day{day:02}.txt"))
}

pub fn solution_path(year: u16, day: u8) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("src/solutions/y{year}/day{day:02}.rs"))
}

/// Reads the session cookie from `AOC_SESSION` or a `.aoc-session` file at the repo root.
fn session() -> Option<String> {
    std::env::var("AOC_SESSION")
        .ok()
        .or_else(|| {
            fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".aoc-session")).ok()
        })
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Downloads the puzzle input with `curl`. Requires a session cookie.
pub fn fetch_input(year: u16, day: u8) -> Result<(), String> {
    let path = input_path(year, day);
    if path.exists() && fs::metadata(&path).map(|m| m.len() > 0).unwrap_or(false) {
        return Err(format!("{} already exists", path.display()));
    }
    let session = session().ok_or("no session cookie: set AOC_SESSION or create .aoc-session")?;
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let out = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--user-agent",
            "github.com/ashenafidl/AOC via curl",
        ])
        .arg("--cookie")
        .arg(format!("session={session}"))
        .arg(&url)
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "download failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&path, out.stdout).map_err(|e| e.to_string())?;
    println!("Downloaded {}", path.display());
    Ok(())
}

const TEMPLATE: &str = r#"pub fn part1(input: &str) -> impl std::fmt::Display {
    let _ = input;
    0
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "");
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
"#;

/// Creates the solution file from the template and fetches (or creates an empty) input.
pub fn scaffold(year: u16, day: u8) -> Result<(), String> {
    let sol = solution_path(year, day);
    if sol.exists() {
        println!("{} already exists", sol.display());
    } else {
        fs::create_dir_all(sol.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&sol, TEMPLATE).map_err(|e| e.to_string())?;
        println!("Created {}", sol.display());
    }
    let solutions = sol.parent().unwrap().parent().unwrap();
    declare_mod(
        &solutions.join(format!("y{year}/mod.rs")),
        &format!("day{day:02}"),
    )?;
    declare_mod(&solutions.join("mod.rs"), &format!("y{year}"))?;

    let input = input_path(year, day);
    if let Err(e) = fetch_input(year, day) {
        eprintln!("Input not downloaded ({e})");
        if !input.exists() {
            fs::create_dir_all(input.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::write(&input, "").map_err(|e| e.to_string())?;
            println!("Created empty {} — paste your input there", input.display());
        }
    }
    Ok(())
}

/// Adds `pub mod <name>;` to `file` (creating it if needed), keeping the
/// declarations sorted and grouped where the existing ones are.
fn declare_mod(file: &Path, name: &str) -> Result<(), String> {
    let decl = format!("pub mod {name};");
    let text = fs::read_to_string(file).unwrap_or_else(|_| {
        "// Day modules. `cargo run -- new <year> <day>` keeps this list up to date.\n".into()
    });
    if text.lines().any(|l| l.trim() == decl) {
        return Ok(());
    }
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let is_decl = |l: &String| l.starts_with("pub mod ");
    let pos = match lines.iter().position(is_decl) {
        Some(first) => {
            let end = first + lines[first..].iter().take_while(|l| is_decl(l)).count();
            first + lines[first..end].partition_point(|l| l.as_str() < decl.as_str())
        }
        None => lines.len(),
    };
    lines.insert(pos, decl);
    fs::write(file, lines.join("\n") + "\n").map_err(|e| e.to_string())
}
