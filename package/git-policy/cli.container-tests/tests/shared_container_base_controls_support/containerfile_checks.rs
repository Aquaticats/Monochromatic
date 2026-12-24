//! What:
//!  Containerfile text checks the TypeScript unit test kept as private helpers.
//! Why:
//!  The Rust integration controls evaluate the live Containerfiles,
//!  the lock values they must omit,
//!  the locked Rust toolchain requirements and the tools the tests start.

/// Import JavaScript whitespace trimming for pacman package words.
use git_policy_cli_container_tests::installation_javascript_text::javascript_trimmed;
/// Import JSON values for the browserslist lock document.
use serde_json::Value;

/// Lines of one pacman instruction,
/// joining backslash continuations.
pub fn pacman_instructions(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut starts: Vec<usize> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.contains("\"pacman\"") {
            starts.push(index);
        }
    }
    let mut instructions: Vec<String> = Vec::new();
    for start in starts {
        let mut gathered: Vec<&str> = Vec::new();
        for line in lines[start..].iter() {
            gathered.push(line);
            // TypeScript trims the end before checking for a line continuation.
            if !line.trim_end().ends_with('\\') {
                break;
            }
        }
        instructions.push(gathered.join(" "));
    }
    return instructions;
}

/// Package names a Containerfile's pacman instructions install.
pub fn installed_packages(text: &str) -> Vec<String> {
    let mut packages: Vec<String> = Vec::new();
    for instruction in pacman_instructions(text) {
        for word in instruction.split('"') {
            let trimmed: &str = javascript_trimmed(word);
            if trimmed.is_empty()
                || trimmed == "pacman"
                || trimmed == ","
                || trimmed == "["
                || trimmed == "]"
                || trimmed.starts_with('-')
            {
                continue;
            }
            packages.push(trimmed.to_owned());
        }
    }
    return packages;
}

/// Problems a Containerfile has with the locked Rust toolchain.
pub fn rust_toolchain_problems(text: &str) -> Vec<String> {
    let installed: Vec<String> = installed_packages(text);
    let mut problems: Vec<String> = Vec::new();
    for name in ["rust", "cargo", "rustfmt", "rust-src"] {
        if installed.iter().any(|word| return word == name) {
            problems.push(format!("the distribution's `{name}` is installed"));
        }
    }
    let requirements: [(&str, &str); 3] = [
        (
            "ARG RUST_TOOLCHAIN",
            "no `ARG RUST_TOOLCHAIN` says which toolchain to install",
        ),
        (
            "rustup toolchain install \"$RUST_TOOLCHAIN\"",
            "the toolchain the argument names is never installed",
        ),
        (
            "rustc --version --verbose",
            "the build never prints the compiler it got",
        ),
    ];
    for (word, sentence) in requirements {
        if !text.contains(word) {
            problems.push(sentence.to_owned());
        }
    }
    return problems;
}

/// Check that a Containerfile types none of the browserslist lock's pinned values.
pub fn browserslist_lock_problems(
    text: &str,
    lock: &Value,
) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    if !text.contains("ARG BROWSERSLIST_DATA_LOCK") {
        problems.push(String::from("no ARG BROWSERSLIST_DATA_LOCK"));
    }
    let lock_object = lock.as_object().expect("browserslist lock is an object");
    let mut pinned_count: usize = 0;
    for (name, entry) in lock_object {
        // The format version and Firefox ESR value pin no npm package.
        if name == "lockVersion" || name == "firefoxEsr" {
            continue;
        }
        pinned_count += 1;
        let version: &str = entry["version"].as_str().expect("package version is text");
        let integrity: &str = entry["integrity"]
            .as_str()
            .expect("package integrity is text");
        if text.contains(name.as_str()) {
            problems.push(format!("Containerfile names package {name}"));
        }
        if text.contains(version) {
            problems.push(format!("Containerfile types version {version} for {name}"));
        }
        if text.contains(integrity) {
            problems.push(format!("Containerfile types integrity for {name}"));
        }
    }
    if pinned_count == 0 {
        problems.push(String::from("browserslist lock pins no package"));
    }
    return problems;
}

/// Names from one tools list that installed packages do not include.
pub fn missing_installed_tools(
    text: &str,
    tools: &[&str],
) -> Vec<String> {
    let installed: Vec<String> = installed_packages(text);
    let mut missing: Vec<String> = Vec::new();
    for tool in tools {
        if !installed.iter().any(|word| return word == tool) {
            missing.push(String::from(*tool));
        }
    }
    return missing;
}

/// Problems with a Containerfile's `ARG CACHYOS_IMAGE` and single stage base.
pub fn base_argument_base_problem(text: &str) -> Option<String> {
    let mut instructions: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        if line.starts_with("FROM ") || line.starts_with("ARG CACHYOS_IMAGE") {
            instructions.push(line);
        }
    }
    let expected_argument: &str = "ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest";
    let expected_stage_prefix: &str = "FROM ${CACHYOS_IMAGE}";
    if instructions.first().copied() != Some(expected_argument) {
        return Some(format!("first base instruction is not {expected_argument}"));
    }
    match instructions.get(1).copied() {
        Some(stage) if stage.starts_with(expected_stage_prefix) => {}
        Some(stage) => {
            return Some(format!(
                "second base instruction does not start with {expected_stage_prefix}: {stage}"
            ));
        }
        None => return Some(String::from("no FROM stage instruction")),
    }
    if text.contains("@sha256:") {
        return Some(String::from("Containerfile carries a digest"));
    }
    return None;
}
