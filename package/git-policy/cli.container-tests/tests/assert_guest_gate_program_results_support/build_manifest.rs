//! Reading committed Pants target arguments and crate source text.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::support::paths::{
    crate_file,
    repository_root,
};

/// Read one crate source file as text.
pub fn source_text_of(relative: &str) -> String {
    let path: PathBuf = crate_file(relative);
    return fs::read_to_string(path.as_path()).expect("crate source is readable");
}

/// Read one committed Pants target's `args` list from the package BUILD file.
pub fn target_args_of(target: &str) -> Vec<String> {
    let manifest_path: PathBuf = repository_root().join("package/git-policy/cli/BUILD");
    let manifest: String =
        fs::read_to_string(manifest_path.as_path()).expect("package BUILD is readable");
    let lines: Vec<&str> = manifest.split('\n').collect();
    let name_line: usize = lines
        .iter()
        .position(|line| return line.trim() == format!("name=\"{target}\","))
        .expect("BUILD holds the named target");
    let after_name: &[&str] = &lines[name_line + 1..];
    let close: usize = after_name
        .iter()
        .position(|line| return line.trim() == ")")
        .expect("target block closes");
    let block: &[&str] = &after_name[..close];
    let args_line: &str = block
        .iter()
        .copied()
        .find(|line| return line.starts_with("    args="))
        .expect("target has an args line");
    let raw_args: &str = args_line[args_line.find("args=").expect("args marker") + 5..].trim();
    let args_text: &str = raw_args.strip_suffix(',').unwrap_or(raw_args);
    let parsed: Value = serde_json::from_str(args_text).expect("target args are JSON");
    let mut words: Vec<String> = Vec::new();
    for item in parsed.as_array().expect("target args are an array") {
        words.push(
            item.as_str()
                .expect("target arg is a string")
                .to_string(),
        );
    }
    return words;
}

/// Return every token's byte position when each occurs in increasing order.
pub fn ordered_positions(
    text: &str,
    tokens: &[&str],
) -> Option<Vec<usize>> {
    let mut positions: Vec<usize> = Vec::new();
    let mut from: usize = 0;
    for token in tokens {
        let offset: usize = text[from..].find(token)?;
        let at: usize = from + offset;
        positions.push(at);
        from = at + token.len();
    }
    return Some(positions);
}
