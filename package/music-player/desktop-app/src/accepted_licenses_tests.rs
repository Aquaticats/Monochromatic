//! Tests of the accepted-license list that the shared notice generator prints in its intro sentence.
//! Why:
//! the old two-space regex matched every indented quoted line of `about.toml`,
//! so the notice listed the target triples as accepted licenses and an indentation change could empty the list
//! silently (issue 3648).

/// What:
/// `use std::io::Write;` brings the `write_all` method for sending an `about.toml` text to node's standard input.
/// Why:
/// the parser runs in node and reads its input from stdin;
/// the sibling `fmt::Write` would write text,
/// not bytes to a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stdin.write(text);
/// ```
use std::io::Write;
/// What:
/// `use std::path::PathBuf;` brings the owned path type for the helper module's location.
/// Why:
/// `PathBuf` owns the joined path across the child-process call,
/// where a borrowed `&Path` of a temporary would not live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const helper: string = join(packageDirectory, '..', '..', 'third-party-notices', 'core', 'src', 'about-config.ts');
/// ```
use std::path::PathBuf;
/// What:
/// `use std::process::{Command, Stdio};` brings the child-process builder and its pipe constants.
/// Why:
/// the tests run the real `acceptedLicenses` function through the installed node,
/// feeding the config on stdin and reading the JSON list from stdout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawnSync('node', ['--input-type=module-typescript', '-e', script], { input: config });
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// `script` is the node eval program that imports `about-config.ts` and prints its result as JSON.
/// Why:
/// one small program drives every case;
/// `process.argv[1]` carries the helper's absolute path so Windows paths resolve through `pathToFileURL`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = "const { pathToFileURL } = await import('node:url'); const { acceptedLicenses } = await import(pathToFileURL(process.argv[1]).href); ...";
/// ```
const NODE_SCRIPT: &str = "const { pathToFileURL } = await import('node:url');\n\
const { acceptedLicenses } = await import(pathToFileURL(process.argv[1]).href);\n\
let input = '';\n\
for await (const chunk of process.stdin) input += chunk;\n\
process.stdout.write(JSON.stringify(acceptedLicenses(input)));";

/// What:
/// `node_is_available` reports whether node can be started on this machine.
/// Why:
/// The Linux test images include Node for the notice script.
/// A Windows test binary running under Wine may have no Windows Node executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeIsAvailable = (): boolean => { try { spawnSync('node', ['--version']); return true; } catch { return false; } };
/// ```
fn node_is_available() -> bool {
    return Command::new("node").arg("--version").output().is_ok();
}

/// What:
/// `parse_with_node` runs the helper on one `about.toml` text and returns its JSON array or the error text.
/// Why:
/// the test must exercise the same TypeScript function the notice script calls,
/// never a copy of its parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWithNode(config: string): string { /* spawn node with NODE_SCRIPT and return stdout or stderr */ }
/// ```
fn parse_with_node(config: &str) -> Result<String, String> {
    let helper: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../third-party-notices/core/src")
        .join("about-config.ts");
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("-e")
        .arg(NODE_SCRIPT)
        .arg(&helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node should spawn after the availability check");
    {
        let mut stdin = child
            .stdin
            .take()
            .expect("the child should have a stdin pipe");
        stdin
            .write_all(config.as_bytes())
            .expect("the about.toml text should fit the pipe");
    }
    let output = child.wait_with_output().expect("the child should finish");
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
}

/// What:
/// The notices script reads the intro list through `acceptedLicenses`,
/// not its old two-space regex.
/// Why:
/// a correct helper that the script never calls would leave the notice wrong;
/// this checks the wiring (issue 3648).
#[test]
fn the_notice_script_uses_the_accepted_list_parser() {
    let script: String = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../third-party-notices/core/src")
            .join("cargo-runner.ts"),
    )
    .expect("the shared notice generator should be readable");
    assert!(
        script.contains("acceptedLicenses(aboutConfig"),
        "the notices script should call acceptedLicenses on its about.toml text"
    );
    assert!(
        !script.contains("matchAll(/^ {2}"),
        "the notices script should not scan every indented quoted line"
    );
}

/// What:
/// The parser reads only the `accepted` array,
/// even when the `targets` array shares its indentation.
/// Why:
/// the current notice intro listed all eight target triples as accepted licenses,
/// which every reader of `THIRD-PARTY-LICENSES.txt` and `music-player --licenses` met (issue 3648).
#[test]
fn the_accepted_list_holds_no_target_triples() {
    if !node_is_available() {
        return;
    }
    let about: String =
        std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("about.toml"))
            .expect("about.toml should be readable");
    let parsed: String = parse_with_node(&about).expect("the current about.toml should parse");
    assert!(
        parsed.contains("\"MIT\"") && parsed.contains("\"LicenseRef-Slint-Royalty-free-2.0\""),
        "the accepted licenses are present: {parsed}"
    );
    assert!(
        !parsed.contains("x86_64-unknown-linux-gnu")
            && !parsed.contains("aarch64-apple-darwin")
            && !parsed.contains("x86_64-pc-windows-msvc"),
        "no target triple belongs in the accepted list: {parsed}"
    );
}

/// What:
/// The parser accepts any indentation of the `accepted` array,
/// with or without a trailing comma.
/// Why:
/// a formatter can change `about.toml` indentation or drop the last comma,
/// and the notice intro must keep the same list (issue 3648).
#[test]
fn the_accepted_list_parses_any_indentation_and_last_comma() {
    if !node_is_available() {
        return;
    }
    let four_spaces: &str = "accepted = [\n    \"MIT\",\n    \"Apache-2.0\"\n]\n\
targets = [\n  \"x86_64-unknown-linux-gnu\"\n]\n";
    let parsed: String =
        parse_with_node(four_spaces).expect("a differently indented list should parse");
    assert_eq!(parsed, "[\"MIT\",\"Apache-2.0\"]");
    let trailing_comma: &str = "accepted = [\n\t\"MIT\",\n\t\"Apache-2.0\",\n]\n";
    let parsed_again: String = parse_with_node(trailing_comma)
        .expect("a tab-indented list with a trailing comma should parse");
    assert_eq!(parsed_again, "[\"MIT\",\"Apache-2.0\"]");
}

/// What:
/// A missing or empty `accepted` list fails loudly instead of producing an empty intro list.
/// Why:
/// the old regex turned a changed file into the sentence ending `the one listed: .` with no error (issue 3648).
#[test]
fn a_missing_or_empty_accepted_list_is_an_error() {
    if !node_is_available() {
        return;
    }
    let missing: Result<String, String> =
        parse_with_node("targets = [\n  \"x86_64-unknown-linux-gnu\",\n]\n");
    let missing_error: String = missing.expect_err("a missing accepted list should fail");
    assert!(
        missing_error.contains("about.toml has no accepted list"),
        "the error names the missing accepted list: {missing_error}"
    );
    let empty: Result<String, String> = parse_with_node("accepted = [\n]\n");
    let empty_error: String = empty.expect_err("an empty accepted list should fail");
    assert!(
        empty_error.contains("about.toml accepted list is empty"),
        "the error names the empty accepted list: {empty_error}"
    );
}
