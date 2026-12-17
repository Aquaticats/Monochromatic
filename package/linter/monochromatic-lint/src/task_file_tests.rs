//! What:
//!  Controls that the package's `task.ts` passes bare nextest test-name filters to `bin/test-container.ts`.
//! Why:
//!  A filter that starts with `-` reaches nextest as an unknown option,
//!  so the task fails only after the snapshot image has been built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Read task.ts commands and reject dashed filters.
//! ```

/// The package's task file,
/// embedded so the container snapshot carries the text it checks.
const TASK_FILE: &str = include_str!("../task.ts");

/// Extract every `task.ts` command that starts the container test runner.
fn container_test_commands() -> Vec<&'static str> {
    let mut commands: Vec<&'static str> = Vec::new();
    for line in TASK_FILE.lines() {
        let trimmed: &str = line.trim();
        let Some(rest): Option<&str> = trimmed.strip_prefix("run: '") else {
            continue;
        };
        let Some(command): Option<&str> = rest.strip_suffix("',") else {
            continue;
        };
        if command.starts_with("node bin/test-container.ts") {
            commands.push(command);
        }
    }
    return commands;
}

/// Every argument `task.ts` hands the container runner is a bare nextest filter,
/// never a dashed option.
#[test]
fn task_file_container_test_filters_are_bare_names() {
    let commands: Vec<&str> = container_test_commands();
    assert!(!commands.is_empty(), "no container test command found");
    for command in commands {
        for word in command.split_whitespace().skip(2) {
            assert!(
                !word.starts_with('-'),
                "task.ts passes a dashed nextest filter: {command}"
            );
        }
    }
}
