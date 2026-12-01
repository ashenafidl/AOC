//! Discovers solution files under `src/solutions/yYYYY/dayDD.rs` and generates
//! the `(year, day)` dispatch table. The `mod` declarations themselves live in
//! the source tree (so rust-analyzer sees them) and are added by `new`.

use std::{env, fs, path::Path};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/solutions");
    println!("cargo:rerun-if-changed={}", root.display());

    let mut years: Vec<(u16, Vec<u8>)> = Vec::new();
    if let Ok(entries) = fs::read_dir(&root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(year) = name.strip_prefix('y').and_then(|y| y.parse::<u16>().ok()) else {
                continue;
            };
            let mut days: Vec<u8> = fs::read_dir(entry.path())
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|f| {
                    let n = f.file_name().to_string_lossy().into_owned();
                    n.strip_prefix("day")?.strip_suffix(".rs")?.parse().ok()
                })
                .collect();
            days.sort_unstable();
            if !days.is_empty() {
                years.push((year, days));
            }
        }
    }
    years.sort_unstable();

    let mut out = String::new();
    out +=
        "\n/// Every registered (year, day) pair, in order.\npub const DAYS: &[(u16, u8)] = &[\n";
    for (year, days) in &years {
        for day in days {
            out += &format!("    ({year}, {day}),\n");
        }
    }
    out += "];\n\n";

    out += "/// Runs both parts of a solution, returning their outputs as strings.\n";
    out += "#[allow(unused_variables)]\n";
    out += "pub fn dispatch(year: u16, day: u8, input: &str) -> Option<crate::runner::Output> {\n";
    out += "    match (year, day) {\n";
    for (year, days) in &years {
        for day in days {
            out += &format!(
                "        ({year}, {day}) => Some(crate::runner::run(input, |s| self::y{year}::day{day:02}::part1(s).to_string(), |s| self::y{year}::day{day:02}::part2(s).to_string())),\n"
            );
        }
    }
    out += "        _ => None,\n    }\n}\n";

    let dest = Path::new(&env::var("OUT_DIR").unwrap()).join("dispatch.rs");
    fs::write(dest, out).unwrap();
}
