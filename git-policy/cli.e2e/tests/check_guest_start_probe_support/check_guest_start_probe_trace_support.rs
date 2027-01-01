//! Read the JSON-line trace the inert stand-in wrote.

use crate::paths;
use crate::support::RecordedCommand;
use std::fs;
use std::path::Path;

/// Read the JSON-line trace the inert stand-in wrote.
pub fn read_commands(
    trace_path: &Path,
    case_root: &Path,
) -> Vec<RecordedCommand> {
    let Ok(text) = fs::read_to_string(trace_path) else {
        return Vec::new();
    };
    let mut commands: Vec<RecordedCommand> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let words: Vec<String> =
            serde_json::from_str(line).expect("trace line is a JSON string array");
        let Some((program, arguments)) = words.split_first() else {
            continue;
        };
        commands.push(RecordedCommand {
            program: paths::normalize(program.as_str(), case_root),
            arguments: arguments
                .iter()
                .map(|word| return paths::normalize(word.as_str(), case_root))
                .collect(),
        });
    }
    return commands;
}
