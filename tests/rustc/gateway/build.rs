//! Copies the crate without the lines that only Rattle knows.

fn main() {
    let source = "../../../library/gateway/src/lib.rt";
    println!("cargo::rerun-if-changed={source}");
    let text = std::fs::read_to_string(source).unwrap();
    let known: Vec<&str> = text
        .lines()
        // An included file can't have attributes or comments of the whole crate.
        .filter(|line| !line.starts_with("#![") && !line.starts_with("//!") && *line != "#[total]")
        .filter(|line| !["requires", "ensures"].iter().any(|clause| line.trim_start().starts_with(clause)))
        .collect();
    std::fs::write(format!("{}/gateway.rs", std::env::var("OUT_DIR").unwrap()), known.join("\n")).unwrap();
}
