//! What:
//!     Unit controls for reading `file-enforcer outputs` JSON lines.
//! Why:
//!     They check whole-file filtering and every refusal without installing a stand-in program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // generated_paths.test.ts
//! ```

/// Import the output-line parser and its command name from the parent module.
/// What:
///     `super::*` brings `parse_outputs_lines` and `COMMAND` into the test module.
/// Why:
///     These tests feed the parser exact JSON lines and inspect its set or error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseOutputsLines, COMMAND } from './generated_paths.ts';
/// ```
use super::*;

/// What:
///     A sample line whose `wholeFile` field is true.
/// Why:
///     The field shape follows the duplicate-prose brief for the future `file-enforcer outputs` subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHOLE_LINE = '{"type":"outputs","code":"generated-path","path":"CLAUDE.md","rule":"claude-md","kind":"concat","wholeFile":true}';
/// ```
const WHOLE_LINE: &str = r#"{"schemaVersion":1,"sequence":0,"type":"outputs","code":"generated-path","path":"CLAUDE.md","rule":"claude-md","kind":"concat","wholeFile":true}"#;

/// What:
///     A sample line whose `wholeFile` field is false.
/// Why:
///     A generated file that replaces only part of its output is not left out by the whole-file rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTIAL_LINE = '{"type":"outputs","code":"generated-path","path":"package.json","rule":"x","kind":"part","wholeFile":false}';
/// ```
const PARTIAL_LINE: &str = r#"{"schemaVersion":1,"sequence":1,"type":"outputs","code":"generated-path","path":"package.json","rule":"example","kind":"part","wholeFile":false}"#;

/// What:
///     Checks that only `wholeFile:true` generated paths enter the result.
/// Why:
///     The brief excludes a path only when a line carries `"wholeFile":true`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only whole-file generated paths are returned', () => { ... });
/// ```
#[test]
fn only_whole_file_generated_paths_are_returned() {
    let stdout: String = format!("{WHOLE_LINE}\n{PARTIAL_LINE}\n");
    let paths: BTreeSet<String> = parse_outputs_lines(stdout.as_str()).expect("valid lines parse");
    assert_eq!(paths.len(), 1);
    assert!(paths.contains("CLAUDE.md"));
    assert!(!paths.contains("package.json"));
}

/// What:
///     Checks that blank lines and unrelated output kinds are ignored.
/// Why:
///     `file-enforcer outputs` may print other JSON lines such as warnings or summary records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('blank lines and other output kinds are ignored', () => { ... });
/// ```
#[test]
fn blank_lines_and_other_output_kinds_are_ignored() {
    let stdout: String = format!(
        "\n{}\n{}\n{}\n",
        WHOLE_LINE,
        r#"{"type":"summary","count":3}"#,
        r#"{"type":"outputs","code":"other-kind","path":"ignored.md","wholeFile":true}"#
    );
    let paths: BTreeSet<String> = parse_outputs_lines(stdout.as_str()).expect("other kinds parse");
    assert_eq!(paths.len(), 1);
    assert!(paths.contains("CLAUDE.md"));
}

/// What:
///     Checks that a malformed JSON line names the command,
///     line and fix.
/// Why:
///     A broken producer line must stop the scan instead of yielding an incomplete exclusion list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a malformed line is refused with its line number', () => { ... });
/// ```
#[test]
fn a_malformed_line_is_refused_with_its_line_number() {
    let error: String =
        parse_outputs_lines("not json\n").expect_err("invalid JSON must be refused");
    assert!(error.contains(COMMAND));
    assert!(error.contains("line 1"));
    assert!(error.contains("is not JSON"));
    assert!(error.contains("run duplicate-prose again"));
}

/// What:
///     Checks that a non-object JSON line is refused.
/// Why:
///     A line must be a JSON object so `type` and `wholeFile` can be read by field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a non-object JSON line is refused', () => { ... });
/// ```
#[test]
fn a_non_object_json_line_is_refused() {
    let error: String = parse_outputs_lines("[1, 2]\n").expect_err("array line must be refused");
    assert!(error.contains(COMMAND));
    assert!(error.contains("line 1"));
    assert!(error.contains("not a JSON object"));
}

/// What:
///     Checks that an error line from `file-enforcer outputs` stops the run with its message.
/// Why:
///     The producer can report a structured error in a successful exit,
///     and the scan must not continue silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a structured error line stops the run', () => { ... });
/// ```
#[test]
fn a_structured_error_line_stops_the_run() {
    let error: String =
        parse_outputs_lines(r#"{"type":"error","message":"config could not be read"}"#)
            .expect_err("error line must stop the run");
    assert!(error.contains(COMMAND));
    assert!(error.contains("config could not be read"));
    assert!(error.contains("fix file-enforcer outputs"));
}

/// What:
///     Checks that a generated-path line without a string path is refused.
/// Why:
///     A whole-file exclusion with no path could never match a tracked file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a generated-path line without a path is refused', () => { ... });
/// ```
#[test]
fn a_generated_path_line_without_a_path_is_refused() {
    let error: String =
        parse_outputs_lines(r#"{"type":"outputs","code":"generated-path","wholeFile":true}"#)
            .expect_err("missing path must be refused");
    assert!(error.contains(COMMAND));
    assert!(error.contains("no string path"));
}

/// What:
///     Checks that a generated-path line without a boolean wholeFile is refused.
/// Why:
///     A generated-path line that does not say whether it replaces a whole file cannot decide exclusion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a generated-path line without wholeFile is refused', () => { ... });
/// ```
#[test]
fn a_generated_path_line_without_whole_file_is_refused() {
    let error: String =
        parse_outputs_lines(r#"{"type":"outputs","code":"generated-path","path":"CLAUDE.md"}"#)
            .expect_err("missing wholeFile must be refused");
    assert!(error.contains(COMMAND));
    assert!(error.contains("no boolean wholeFile"));
}

/// What:
///     Checks a repository without a `file-enforcer` configuration has no generated paths.
/// Why:
///     `duplicate-prose` must work there,
///     and the line is what `file-enforcer outputs` really prints in such a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('without a configuration nothing is generated', () => { ... });
/// ```
#[test]
fn without_a_configuration_nothing_is_generated() {
    let paths: BTreeSet<String> = paths_of_a_failed_run(
        r#"{"schemaVersion":1,"sequence":0,"type":"error","code":"config-missing","message":"no file-enforcer.config.jsonc in /shop or any directory above it","hint":"run from inside the repository or pass --config"}"#,
        "",
        "exit status: 2",
    )
    .expect("a missing configuration is no failure");
    assert!(paths.is_empty());
}

/// What:
///     Checks every other failure stops the run and names the reason,
///     from the error line first and from standard error otherwise.
/// Why:
///     The scan must not go on without the list,
///     and the person needs the reason to repair it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('another failure names its reason', () => { ... });
/// ```
#[test]
fn another_failure_names_its_reason() {
    let line: &str =
        r#"{"type":"error","code":"config-invalid","message":"rule two has no output"}"#;
    // Each case holds standard output, standard error and the reason the message must name.
    let cases: [(&str, &str, &str); 3] = [
        (line, "a log line", "rule two has no output"),
        ("not json", "the disk is full", "the disk is full"),
        ("", "", "it gave no reason"),
    ];
    for (stdout, stderr, reason) in cases {
        let error: String =
            paths_of_a_failed_run(stdout, stderr, "exit status: 2").expect_err("the run must stop");
        assert!(error.contains(COMMAND), "{error}");
        assert!(error.contains("exit status: 2"), "{error}");
        assert!(error.contains(reason), "{error}");
    }
}
