//! What:
//!  Controls that the package's `mise.toml` passes bare nextest test-name filters to `bin/test-container.ts`.
//! Why:
//!  A filter that starts with `-` reaches nextest as an unknown option,
//!  so the task fails only after the snapshot image has been built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Read mise.toml commands and reject dashed filters.
//! ```

/// The package's task definitions,
/// embedded so the container snapshot carries the text it checks.
const MISE_TOML: &str = include_str!("../mise.toml");

/// Extract every `mise.toml` command that starts the container test runner.
fn container_test_commands() -> Vec<&'static str> {
    let mut commands: Vec<&'static str> = Vec::new();
    for line in MISE_TOML.lines() {
        let Some(start): Option<usize> = line.find("node bin/test-container.ts") else {
            continue;
        };
        let rest: &str = &line[start..];
        let end: usize = rest
            .find(['\'', '"',])
            .unwrap_or(rest.len());
        commands.push(rest[..end].trim());
    }
    return commands;
}

/// Every argument `mise.toml` hands the container runner is a bare nextest filter,
/// never a dashed option.
#[test]
fn mise_toml_container_test_filters_are_bare_names() {
    let commands: Vec<&str> = container_test_commands();
    assert!(!commands.is_empty(), "no container test command found");
    for command in commands {
        for word in command.split_whitespace().skip(2) {
            assert!(
                !word.starts_with('-'),
                "mise.toml passes a dashed nextest filter: {command}"
            );
        }
    }
}
