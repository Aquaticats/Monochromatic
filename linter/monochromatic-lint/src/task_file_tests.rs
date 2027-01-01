//! What:
//!  Controls that the package's committed `BUILD` passes bare nextest test-name filters to `bin/test-container.ts`.
//! Why:
//!  A filter that starts with `-` reaches nextest as an unknown option,
//!  so the task fails only after the snapshot image has been built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Read BUILD target arguments and reject dashed filters.
//! ```

/// The package's task definitions,
/// embedded so the container snapshot carries the text it checks.
const BUILD_FILE: &str = include_str!("../BUILD");

/// Extract the quoted words of one Starlark argument list line.
fn quoted_words(line: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut quote: Option<char> = None;
    let mut current: String = String::new();
    for character in line.chars() {
        if let Some(open) = quote {
            if character == open {
                words.push(current.clone());
                current.clear();
                quote = None;
            } else {
                current.push(character);
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        }
    }
    return words;
}

/// Extract every `BUILD` argument list that starts the container test runner.
fn container_test_commands() -> Vec<Vec<String>> {
    let mut commands: Vec<Vec<String>> = Vec::new();
    // The formatter puts each item of a long list on its own line; this puts the list back on one.
    let joined: String = BUILD_FILE
        .replace(",\n    ]", "]")
        .replace("\n    ]", "]")
        .replace("\n        \"", " \"")
        .replace("\n        '", " '");
    for line in joined.lines() {
        if !line.contains("\"bin/test-container.ts\"") {
            continue;
        }
        let words: Vec<String> = quoted_words(line);
        let Some(start): Option<usize> = words
            .iter()
            .position(|word| return word == "bin/test-container.ts")
        else {
            continue;
        };
        commands.push(words[start..].to_vec());
    }
    return commands;
}

/// Every argument `BUILD` hands the container runner is a bare nextest filter,
/// never a dashed option.
#[test]
fn build_container_test_filters_are_bare_names() {
    let commands: Vec<Vec<String>> = container_test_commands();
    assert!(!commands.is_empty(), "no container test command found");
    for command in commands {
        for word in command.iter().skip(1) {
            assert!(
                !word.starts_with('-'),
                "BUILD passes a dashed nextest filter: {}",
                command.join(" ")
            );
        }
    }
}
