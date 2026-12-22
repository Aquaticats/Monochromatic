//! Reading one Pants target's own words from the Git wrapper's BUILD file.

use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};

/// The flags a cargo line uses to choose which targets it builds and runs.
const TARGET_SELECTION_FLAGS: [&str; 10] = [
    "--all-targets",
    "--bench",
    "--benches",
    "--bin",
    "--bins",
    "--example",
    "--examples",
    "--lib",
    "--test",
    "--tests",
];

/// The selection flags that take the name of one target as the word after them.
const SELECTION_FLAGS_THAT_NAME_A_TARGET: [&str; 4] =
    ["--bench", "--bin", "--example", "--test"];

/// The repository root holding the package's committed BUILD file.
pub fn repository_root() -> PathBuf {
    let manifest: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .expect("manifest folder exists");
    let root: &Path = manifest
        .ancestors()
        .nth(3)
        .expect("repository root is three parents above the sidecar");
    return root.to_path_buf();
}

/// Read the words one target of `package/git-policy/cli/BUILD` runs.
pub fn task_run_words_of(task: &str) -> Vec<String> {
    let build_path: PathBuf = repository_root()
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("BUILD");
    let build_text: String =
        std::fs::read_to_string(build_path.as_path()).expect("cli BUILD is readable");
    let lines: Vec<&str> = build_text.split('\n').collect();
    let target: String = task.replace(':', ".");
    let name_line: String = format!("name=\"{target}\",");
    let at: usize = lines
        .iter()
        .position(|line| return line.trim() == name_line)
        .unwrap_or_else(|| panic!("BUILD holds no target named {target}"));
    let close: usize = lines
        .iter()
        .enumerate()
        .skip(at.saturating_add(1))
        .find(|(_, line)| return **line == ")")
        .map(|(index, _)| return index)
        .unwrap_or(lines.len());
    let block: &[&str] = &lines[at..close];
    if let Some(command_line) = block
        .iter()
        .find(|line| return line.trim().starts_with("command="))
    {
        let raw_command: &str = command_line
            .split_once("command=")
            .expect("command line holds command=")
            .1
            .trim();
        let command_json: &str = raw_command.strip_suffix(',').unwrap_or(raw_command);
        let command_text: String =
            serde_json::from_str::<String>(command_json).expect("command is JSON text");
        let after_exec: &str = command_text.strip_prefix("exec ").unwrap_or(command_text.as_str());
        let mut words: Vec<String> = after_exec.split(' ').map(String::from).collect();
        if words.last().map(String::as_str) == Some("\"$@\"") {
            words.pop();
        }
        return words;
    }
    let runnable_line: &str = block
        .iter()
        .find(|line| return line.trim().starts_with("runnable="))
        .unwrap_or_else(|| panic!("the {target} target has no runnable or command"));
    let runnable: &str = runnable_line
        .split('"')
        .nth(1)
        .expect("runnable is quoted");
    let program: String = match runnable {
        "//:cargo" => String::from("cargo"),
        "//:node" => String::from("node"),
        other => other.to_owned(),
    };
    let args_line: &str = block
        .iter()
        .find(|line| return line.trim().starts_with("args="))
        .unwrap_or_else(|| panic!("the {target} target has no args"));
    let raw_args: &str = args_line
        .split_once("args=")
        .expect("args line holds args=")
        .1
        .trim();
    let args_json: &str = raw_args.strip_suffix(',').unwrap_or(raw_args);
    let value: Value = serde_json::from_str(args_json).expect("args is JSON");
    let entries: &Vec<Value> = value.as_array().expect("args is a list");
    let mut words: Vec<String> = vec![program];
    for entry in entries {
        words.push(entry.as_str().expect("args entry is text").to_owned());
    }
    return words;
}

/// The target-selection words in one cargo line,
/// in the order it writes them.
pub fn target_selection_of(words: &[String]) -> Vec<String> {
    let mut selection: Vec<String> = Vec::new();
    for (index, word) in words.iter().enumerate() {
        if !TARGET_SELECTION_FLAGS.contains(&word.as_str()) {
            continue;
        }
        selection.push(word.clone());
        if !SELECTION_FLAGS_THAT_NAME_A_TARGET.contains(&word.as_str()) {
            continue;
        }
        if let Some(name) = words.get(index.saturating_add(1)) {
            selection.push(name.clone());
        }
    }
    return selection;
}
