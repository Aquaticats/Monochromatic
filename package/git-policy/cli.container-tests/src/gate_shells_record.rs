//! Reading the gate record's list of the shells it asked with their versions,
//! writing those lines into the gate log,
//! and refusing a new record in which one required shell is absent.
//! A record made by an older gate has no shell lines and still reads as a record.

/// Import the sorted map of shell names to their version lines.
///
/// What:
///     `BTreeMap<String, String>` keeps one version per shell name in sorted order;
///     its sibling `HashMap` would not order them for stable report lines.
/// Why:
///     The report prints every shell in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versions = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the console the report prints its lines through.
use crate::remote_verdict_console::RemoteGateConsole;

/// The shells the printed command is for and the gate asks.
pub const SHELLS_THE_GATE_ASKS: [&str; 5] = ["bash", "zsh", "ksh", "fish", "pwsh"];

/// The mark that opens a new record's shell header line.
pub const GATE_SHELLS_MARK: &str = "GATE-SHELLS=";

/// The mark that opens one shell's version line.
pub const GATE_SHELL_MARK: &str = "GATE-SHELL=";

/// The shells one new gate record names and their versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateShellsRecord {
    /// Each shell's name and the version line its own `--version` printed.
    pub versions: BTreeMap<String, String>,
}

/// Read the last shell header and every shell version line of a gate record.
/// `Ok(None)` is an older record with no shell lines.
pub fn gate_shells_record_of(text: &str) -> Result<Option<GateShellsRecord>, String> {
    let mut saw_shells_mark: bool = false;
    let mut versions: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if line.contains(GATE_SHELLS_MARK) {
            saw_shells_mark = true;
        }
        let Some(at) = line.find(GATE_SHELL_MARK) else {
            continue;
        };
        let rest: &str = &line[at + GATE_SHELL_MARK.len()..];
        let Some((name, version)) = rest.split_once(" VERSION=") else {
            return Err(String::from(
                "its GATE-SHELL= line does not carry a shell name and VERSION=",
            ));
        };
        let trimmed_name: &str = name.trim();
        let trimmed_version: &str = version.trim();
        if trimmed_name.is_empty() || trimmed_version.is_empty() {
            return Err(String::from(
                "its GATE-SHELL= line has an empty shell name or version",
            ));
        }
        versions.insert(trimmed_name.to_owned(), trimmed_version.to_owned());
    }
    if !saw_shells_mark && versions.is_empty() {
        return Ok(None);
    }
    return Ok(Some(GateShellsRecord {
        versions,
    }));
}

/// The report lines about the record's shells and whether the gate may read green.
pub fn shells_verdict_lines_of(text: &str) -> (Vec<String>, bool) {
    let record: Result<Option<GateShellsRecord>, String> = gate_shells_record_of(text);
    match record {
        Err(reason) => {
            return (
                vec![format!(
                    "shells: the gate record's shell list cannot be read ({reason}), so this gate is not green"
                )],
                false,
            );
        }
        Ok(None) => {
            return (Vec::new(), true);
        }
        Ok(Some(found)) => {
            let mut missing: Vec<&str> = Vec::new();
            for shell in SHELLS_THE_GATE_ASKS {
                if !found.versions.contains_key(shell) {
                    missing.push(shell);
                }
            }
            if !missing.is_empty() {
                return (
                    vec![format!(
                        "shells: the gate record names no version for {}, so this gate is not green",
                        missing.join(", ")
                    )],
                    false,
                );
            }
            let mut lines: Vec<String> = Vec::new();
            for shell in SHELLS_THE_GATE_ASKS {
                let version: &str = match found.versions.get(shell) {
                    Some(reported) => reported.as_str(),
                    None => "",
                };
                lines.push(format!("shells: {shell} {version}"));
            }
            return (lines, true);
        }
    }
}

/// Print one record's shell verdict lines and answer whether the record was accepted.
pub fn report_shells_verdict_of(
    log_text: &str,
    console: &mut dyn RemoteGateConsole,
) -> bool {
    let (lines, accepted) = shells_verdict_lines_of(log_text);
    for line in lines {
        console.stdout_line(line.as_str());
    }
    return accepted;
}

/// The shell lines that write the shell header and each present shell's version into one log.
pub fn shells_record_lines_of(log_path: &str) -> Vec<String> {
    return vec![
        format!(
            "printf '%s %s\\n' \"$(date +%s)\" '{GATE_SHELLS_MARK}asked' | tee --append {log_path}"
        ),
        String::from("for gate_shell in bash zsh ksh fish pwsh; do"),
        String::from("  if command -v \"$gate_shell\" > /dev/null 2>&1; then"),
        String::from(
            "    gate_shell_version=$(\"$gate_shell\" --version 2>&1 | awk 'NF { print; exit }' || true)",
        ),
        String::from("    if test -n \"$gate_shell_version\"; then"),
        format!(
            "      printf '%s {GATE_SHELL_MARK}%s VERSION=%s\\n' \"$(date +%s)\" \"$gate_shell\" \"$gate_shell_version\" | tee --append {log_path}"
        ),
        String::from("    fi"),
        String::from("  fi"),
        String::from("done"),
    ];
}

/// Tests of the gate record's shell list and its generator.
#[cfg(test)]
#[path = "gate_shells_record_tests.rs"]
mod gate_shells_record_tests;
