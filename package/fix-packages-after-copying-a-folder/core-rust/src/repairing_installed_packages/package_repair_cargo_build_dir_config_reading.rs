//! What:
//!  One Cargo configuration file's `build.target-dir` and `build.build-dir` values,
//!  read as plain one-line strings and refusing every spelling this reader does not understand.
//! Why:
//!   A missed or misread key could place the build directory inside the worktree while the add defers
//!  the workspace's look,
//!  so every unusual shape answers an error and the caller settles the workspace before the answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const paths = readBuildPaths(configFilePath); // { targetDir?: string; buildDir?: string } | Error
//! ```

/// Import the borrowed filesystem path type.
use std::path::Path;

/// What:
///  One configuration file's two `[build]` path values.
/// Why:
///   A file is parsed apart from the merging rule so one parser covers every file of the hierarchy.
pub(super) struct ParsedPaths {
    /// The file's `build.target-dir`,
    /// when the file sets it once.
    pub(super) target_dir: Option<String>,
    /// The file's `build.build-dir`,
    /// when the file sets it once.
    pub(super) build_dir: Option<String>,
}

/// What:
///  The value part of one TOML assignment as a plain one-line string,
///  or an error for any spelling this reader does not parse completely.
/// Why:
///   A value it does not understand could place the build directory anywhere,
///   so the caller settles the workspace before the answer rather than guess.
fn parse_string_value(raw: &str) -> Result<String, ()> {
    let trimmed: &str = raw.trim();
    let bytes: &[u8] = trimmed.as_bytes();
    let Some(first) = bytes.first() else {
        return Err(());
    };
    if trimmed.starts_with("\"\"\"") || trimmed.starts_with("'''") {
        return Err(());
    }
    if *first == b'"' {
        let mut text: String = String::new();
        let mut index: usize = 1;
        while index < bytes.len() {
            let byte: u8 = bytes[index];
            if byte == b'\\' {
                return Err(());
            }
            if byte == b'"' {
                let rest: &str = trimmed[index + 1..].trim();
                if !rest.is_empty() && !rest.starts_with('#') {
                    return Err(());
                }
                return Ok(text);
            }
            let character: char = trimmed[index..].chars().next().ok_or(())?;
            text.push(character);
            index += character.len_utf8();
        }
        return Err(());
    }
    if *first == b'\'' {
        let Some(close) = trimmed[1..].find('\'') else {
            return Err(());
        };
        let text: &str = &trimmed[1..1 + close];
        let rest: &str = trimmed[2 + close..].trim();
        if !rest.is_empty() && !rest.starts_with('#') {
            return Err(());
        }
        return Ok(text.to_owned());
    }
    return Err(());
}

/// What:
///  Whether one trimmed line opens or closes a `[build]` section,
///  answering the section's name when it is a plain table header.
/// Why:
///   Only keys directly under `[build]` set these two paths;
///  a header shape this reader cannot read must not hide a later key.
fn simple_section(line: &str) -> Result<Option<String>, ()> {
    let without_comment: &str = match line.find('#') {
        Some(at) => line[..at].trim(),
        None => line.trim(),
    };
    if !without_comment.starts_with('[') {
        return Ok(None);
    }
    if without_comment.starts_with("[[") {
        return if without_comment.ends_with("]]") {
            Ok(Some(String::new()))
        } else {
            Err(())
        };
    }
    if !without_comment.ends_with(']') {
        return Err(());
    }
    let inner: &str = &without_comment[1..without_comment.len() - 1];
    if inner.contains('[') || inner.contains(']') {
        return Err(());
    }
    let trimmed: &str = inner.trim();
    let unquoted: &str = trimmed.trim_matches('"').trim_matches('\'').trim();
    if unquoted == "build" {
        return Ok(Some(String::from("build")));
    }
    return Ok(Some(String::new()));
}

/// What:
///  The normalized dotted key of one assignment line,
///  or an error when its spelling is one this reader does not parse completely.
/// Why:
///   TOML allows whitespace around dotted keys;
///  a quoted or malformed key beside `build-dir` or `target-dir` must be refused rather than missed.
fn assignment_key(raw: &str) -> Result<String, ()> {
    if raw.contains('\'') || raw.contains('"') || raw.contains('=') {
        return Err(());
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in raw.split('.') {
        let trimmed: &str = part.trim();
        if trimmed.is_empty() {
            return Err(());
        }
        parts.push(trimmed);
    }
    return Ok(parts.join("."));
}

/// What:
///  The `build.target-dir` and `build.build-dir` values one configuration file sets,
///  refusing anything the reader cannot parse with certainty.
/// Why:
///   A missed or misread key could place the build directory inside the worktree while the add defers the workspace,
///   which is the wrong result this change must keep impossible.
pub(super) fn read_build_paths(path: &Path) -> Result<ParsedPaths, ()> {
    let text: String = match std::fs::read_to_string(path) {
        Ok(found) => found,
        Err(_) => return Err(()),
    };
    let mut in_build: bool = false;
    let mut paths: ParsedPaths = ParsedPaths {
        target_dir: None,
        build_dir: None,
    };
    for raw_line in text.lines() {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let section: Option<String> = simple_section(line)?;
            in_build = section.as_deref() == Some("build");
            continue;
        }
        let Some(equals) = line.find('=') else {
            if line.contains("build-dir") || line.contains("target-dir") {
                return Err(());
            }
            continue;
        };
        let key_raw: &str = line[..equals].trim();
        let value_raw: &str = line[equals + 1..].trim();
        let key: String = match assignment_key(key_raw) {
            Ok(found) => found,
            Err(()) => {
                if line.contains("build-dir")
                    || line.contains("target-dir")
                    || key_raw.contains("include")
                {
                    return Err(());
                }
                continue;
            }
        };
        if key == "include" {
            return Err(());
        }
        let target: bool = (in_build && key == "target-dir") || key == "build.target-dir";
        let build: bool = (in_build && key == "build-dir") || key == "build.build-dir";
        if !target && !build {
            if line.contains("build-dir") || line.contains("target-dir") {
                return Err(());
            }
            continue;
        }
        let value: String = parse_string_value(value_raw)?;
        if target {
            if paths.target_dir.is_some() {
                return Err(());
            }
            paths.target_dir = Some(value);
        } else {
            if paths.build_dir.is_some() {
                return Err(());
            }
            paths.build_dir = Some(value);
        }
    }
    return Ok(paths);
}
