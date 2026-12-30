//! Writes the precompiled builtin rules and their name sidecar from the rule text.
//!
//! What:
//!  reads `package/forbidden-strings/cli/data/builtin-rules.txt`,
//!  parses it through the scanner's shared rule parser,
//!  compiles the whole rule set once through the `forbidden-regex` engine,
//!  and writes the serialized bytes plus one section-name line per rule under `package/forbidden-strings/cli/data/`.
//! Why:
//!  the scanner embeds those two files instead of compiling the baseline in every build;
//!  one Pants target regenerates them from the rules,
//!  and the package's `builtin_precompiled` test fails when they are stale.
//! Gotcha:
//!  run it with `pants --no-pantsd export-codegen //package/forbidden-strings/cli:generate.precompiled`,
//!  never by hand without checking the package test.

/// Registers the shared redacted load-error type used by the included parser modules.
#[path = "../../../cli/src/rule/frx/error.rs"]
mod error;

/// Registers the shared literal-to-verbose-dialect escaper used by the parser.
#[path = "../../../cli/src/rule/frx/escape.rs"]
mod escape;

/// Registers the shared rule-file format autodetector and legacy line parser.
#[path = "../../../cli/src/rule/frx/format.rs"]
mod format;

/// Registers the shared tail-format sectioned parser the format module routes through.
#[path = "../../../cli/src/rule/frx/sections.rs"]
mod sections;

/// Registers the shared finder of spaces the engine skips in one-line patterns.
#[path = "../../../cli/src/rule/frx/space_the_engine_skips.rs"]
mod space_the_engine_skips;

/// Imports the engine's compiled ruleset type this generator serializes.
use forbidden_regex::RegexSet;

/// Compiles the committed rule text and writes both committed derived files.
///
/// What:
///  resolves the package data files relative to this crate's manifest directory,
///  parses and compiles the rules fail-closed,
///  serializes the set with `to_bytes`,
///  and writes the bytes and the newline-separated rule-name sidecar in compiled order.
/// Why:
///  the checker compares the embedded bytes against compiling the rules,
///  so this generator must apply the same parser and whole-set compile.
fn main() -> std::process::ExitCode {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(repository_root) = manifest_dir.ancestors().nth(3) else {
        eprintln!("generator manifest directory has no repository-root ancestor");
        return std::process::ExitCode::FAILURE;
    };

    let data_directory = repository_root.join("package/forbidden-strings/cli/data");
    let rules_path = data_directory.join("builtin-rules.txt");
    let precompiled_path = data_directory.join("builtin-rules-precompiled.bin");
    let names_path = data_directory.join("builtin-rules-names.txt");

    let rule_text = match std::fs::read_to_string(&rules_path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("read {}: {error}", rules_path.display());
            return std::process::ExitCode::FAILURE;
        }
    };
    let rules = match format::parse_rules(&rule_text) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("parse builtin rules: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    // Map each parsed rule to its engine-ready pattern before the single whole-set compile.
    let patterns: Vec<String> = rules
        .iter()
        .map(|rule| return rule.pattern.clone())
        .collect();
    let set = match RegexSet::new(&patterns) {
        Ok(compiled) => compiled,
        Err(error) => {
            eprintln!("compile builtin rules: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let bytes = match set.to_bytes() {
        Ok(serialized) => serialized,
        Err(error) => {
            eprintln!("serialize builtin rules: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(&precompiled_path, &bytes) {
        eprintln!("write {}: {error}", precompiled_path.display());
        return std::process::ExitCode::FAILURE;
    }

    // One line per rule in compiled order: the section name or an empty line for an unnamed rule.
    let mut names_text = String::new();
    for rule in &rules {
        names_text.push_str(rule.name.as_deref().unwrap_or(""));
        names_text.push('\n');
    }
    if let Err(error) = std::fs::write(&names_path, names_text.as_bytes()) {
        eprintln!("write {}: {error}", names_path.display());
        return std::process::ExitCode::FAILURE;
    }

    println!(
        "wrote {} ({} bytes) and {} ({} bytes) from {} rules",
        precompiled_path.display(),
        bytes.len(),
        names_path.display(),
        names_text.len(),
        rules.len(),
    );
    return std::process::ExitCode::SUCCESS;
}
