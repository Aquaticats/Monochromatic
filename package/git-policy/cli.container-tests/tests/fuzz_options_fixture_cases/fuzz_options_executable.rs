//! What:
//!  Replays `fixtures/fuzz-plan-inputs/executable.json` against PATH executable discovery.
//! Why:
//!  Candidate order,
//!  directories,
//!  symlinks,
//!  relative PATH entries and the not-found refusal must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.equal(await executable(testCase.input.name), testCase.outcome);
//! ```

/// What:
///  `executable` is the PATH discovery function under replay.
/// Why:
///  The test builds each fixture tree and calls this typed API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executable } from './fuzz-inputs.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_inputs::{
    FuzzInputsError,
    executable,
};
/// What:
///  `Value` is the parsed JSON fixture document.
/// Why:
///  Captured cases and expected outcomes are JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The resolver takes the disposable working folder as a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  Bring the shared fixture helpers into this test module.
/// Why:
///  `fuzz_options_fixture_support` materializes trees and reads fixture fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, boolean, field, load_fixture, materialize_tree, path_text, placeholders, string } from './support';
/// ```
use crate::fuzz_options_support::{
    array,
    boolean,
    field,
    load_fixture,
    materialize_tree,
    path_text,
    placeholders,
    string,
};

/// What:
///  The committed executable discovery fixture document.
/// Why:
///  It holds PATH candidate cases and expected absolute results or refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/fuzz-plan-inputs/executable.json'));
/// ```
const EXECUTABLE_FIXTURE: &str = include_str!("../../fixtures/fuzz-plan-inputs/executable.json");

/// What:
///  `executable_cases_match_captured_outcomes` replays every candidate and refusal case.
/// Why:
///  A PATH entry order or symlink following regression changes the chosen executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) { ... }
/// ```
#[test]
fn executable_cases_match_captured_outcomes() {
    let fixture: Value = load_fixture(EXECUTABLE_FIXTURE);
    let cases: &[Value] = array(field(&fixture, "cases"));
    assert!(!cases.is_empty(), "fixture holds executable cases");
    // What: `scratch_parent` is the build folder where disposable case roots are made.
    // Why:  The repository keeps scratch out of `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratchParent = CargoTargetTmpDir;
    // ```
    let scratch_parent: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for case in cases {
        // What: `case_id` names the captured executable case.
        // Why:  Each case builds its own disposable tree under a folder named by it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const caseId = testCase.id;
        // ```
        let case_id: &str = string(field(case, "id"));
        // What: `scratch` owns the disposable case directory for this iteration.
        // Why:  Dropping it removes the tree after the case completes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scratch = await mkdtemp(join(scratchParent, caseId));
        // ```
        let scratch = match tempfile::Builder::new()
            .prefix(case_id)
            .tempdir_in(scratch_parent)
        {
            Ok(scratch) => scratch,
            Err(error) => panic!("create scratch for {case_id}: {error}"),
        };
        // What: `case_root` corresponds to `<root>` in the captured case.
        // Why:  Input paths and expected results use that placeholder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const caseRoot = scratch.path();
        // ```
        let case_root: &Path = scratch.path();
        let input: &Value = field(case, "input");
        // Materialize fixture files under `<root>/case`, as the capture did.
        materialize_tree(
            &case_root.join("case"),
            array(field(input, "files")),
        );
        // What: `name` is the executable name or absolute path after placeholder expansion.
        // Why:  The function resolves relative names against PATH entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = expand(testCase.input.name);
        // ```
        let name: String = placeholders(string(field(input, "name")), case_root, None);
        // What: `path_value` is the captured PATH text after placeholder expansion.
        // Why:  Empty and relative PATH entries resolve against the working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathValue = expand(testCase.input.path);
        // ```
        let path_value: String = placeholders(string(field(input, "path")), case_root, None);
        // What: `cwd` is the captured working folder after placeholder expansion.
        // Why:  Relative PATH entries and empty entries resolve against it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cwd = expand(testCase.input.cwd);
        // ```
        let cwd: String = placeholders(string(field(input, "cwd")), case_root, None);
        let result = executable(&name, Some(path_value.as_str()), Path::new(&cwd));
        let outcome: &Value = field(case, "outcome");
        let accepted: bool = boolean(field(outcome, "ok"));
        if accepted {
            // What: `found` is the discovered executable path.
            // Why:  The expected value records the exact resolved path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = await executable(name);
            // ```
            let found = match result {
                Ok(found) => found,
                Err(error) => panic!("{case_id} should find an executable, got {error}"),
            };
            let expected: String = placeholders(
                string(field(outcome, "value")),
                case_root,
                None,
            );
            assert_eq!(path_text(&found), expected, "{case_id}");
        } else {
            // What: `error` is the typed discovery refusal.
            // Why:  The expected error keeps the TypeScript name and sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let error;
            // try { await executable(name); } catch (caught) { error = caught; }
            // ```
            let error = match result {
                Ok(found) => panic!("{case_id} should fail, found {}", path_text(&found)),
                Err(error) => error,
            };
            let expected_error: &Value = field(outcome, "error");
            assert_eq!(
                error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            let expected_message: String = placeholders(
                string(field(expected_error, "message")),
                case_root,
                None,
            );
            assert_eq!(error.to_string(), expected_message, "{case_id}");
        }
    }
}

/// What:
///  `a_symlink_loop_is_a_candidate_error` checks the non-ignored access failure branch.
/// Why:
///  The TypeScript code rethrows an error that is not a missing or unreadable candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await executable('tool'); } catch (error) { expect(error.name).toBe('Error'); }
/// ```
#[test]
fn a_symlink_loop_is_a_candidate_error() {
    let scratch_parent: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let scratch = match tempfile::Builder::new()
        .prefix("executable-loop-")
        .tempdir_in(scratch_parent)
    {
        Ok(scratch) => scratch,
        Err(error) => panic!("create executable loop scratch: {error}"),
    };
    // What: `loop_path` is a symlink pointing at its own name.
    // Why:  Following it fails with a filesystem loop rather than a missing path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loopPath = join(scratch.path(), 'tool');
    // await symlink('tool', loopPath);
    // ```
    let loop_path = scratch.path().join("tool");
    if let Err(error) = std::os::unix::fs::symlink("tool", &loop_path) {
        panic!("create symlink loop: {error}");
    }
    let path_value: String = path_text(scratch.path());
    let result = executable("tool", Some(path_value.as_str()), scratch.path());
    match result {
        Err(FuzzInputsError::CandidateUnreadable { path, message }) => {
            assert_eq!(path, loop_path);
            assert!(!message.is_empty());
        }
        other => panic!("symlink loop should be a candidate error, got {other:?}"),
    }
}
