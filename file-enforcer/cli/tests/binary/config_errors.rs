//! What:
//!  The binary tests for the two ways a config file can be wrong.
//! Why:
//! A config that does not parse,
//! and a config whose fields are wrong,
//! each get one line naming the file and the position of the fault,
//! and both exit two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe("the two ways a config file can be wrong", () => { it("...", () => { ... }); });
//! ```

use crate::support::{
    Harness,
    config_path,
};

#[test]
fn a_config_syntax_error_is_exit_two_with_path_line_and_column() {
    let harness = Harness::new();
    harness.write("file-enforcer.config.jsonc", "{\n  \"rules\": [,]\n}");
    let (code, lines) = harness.run(&["check"]);
    assert_eq!(code, 2);
    assert_eq!(lines[0]["code"], "config-syntax");
    let message = lines[0]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("file-enforcer.config.jsonc:2:"),
        "{message}"
    );
    assert!(config_path(&harness).exists());
}

/// What:
///  The exit status and message when a config still names a removed rule kind.
/// Why:
///  A person with an older configuration sees only this line,
///  so it has to say the kind is gone and name the replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a removed kind is exit two and names its replacement', () => { ... });
/// ```
#[test]
fn a_removed_rule_kind_is_exit_two_and_names_its_replacement() {
    let cases = [
        (
            r#"{"rules": [{"kind": "directory-path-list", "id": "b", "output": "o", "directories": []}]}"#,
            "the directory-path-list kind is gone; chromapm's shell hook reads the folder list from environment.folders in chromapm.plan.jsonc instead",
        ),
        (
            r#"{"rules": [{"kind": "shell-path", "id": "p", "declaration": "d.json", "directories": [], "bashOutput": "b", "fishOutput": "f"}]}"#,
            "the shell-path kind is gone; chromapm's shell hook adds the folders from environment.folders in chromapm.plan.jsonc to PATH after cd",
        ),
    ];
    for (config, expected) in cases {
        let harness = Harness::new();
        harness.write("file-enforcer.config.jsonc", config);
        let (code, lines) = harness.run(&["check"]);
        assert_eq!(code, 2, "{lines:?}");
        assert_eq!(lines[0]["code"], "config-invalid", "{lines:?}");
        let message = lines[0]["message"].as_str().unwrap_or_default();
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn a_config_field_error_is_exit_two_with_path_line_column_and_pointer() {
    let harness = Harness::new();
    harness.write(
        "file-enforcer.config.jsonc",
        "{\n  \"rules\": [\n    {\"kind\": \"mirror\", \"id\": \"m\", \"from\": \"a\", \"to\": \"/abs\"}\n  ]\n}",
    );
    let (code, lines) = harness.run(&["check"]);
    assert_eq!(code, 2, "{lines:?}");
    assert_eq!(lines[0]["code"], "config-invalid");
    let message = lines[0]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("file-enforcer.config.jsonc:3:54: /rules/0/to: "),
        "{message}"
    );
}
