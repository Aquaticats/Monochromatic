//! What:
//!  Replays `fixtures/fuzz-plan-inputs/copy-inputs.json` against the fuzz input copy.
//! Why:
//!  Copied wrapper entries,
//!  fuzz package inputs,
//!  file modes,
//!  rewritten symlinks and both refusal sentences must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepEqual(copyInputs(case.input), case.outcome);
//! ```

/// What:
///  `copy_inputs` and `SnapshotEntry` are the copy function and entry record under replay.
/// Why:
///  The test builds the captured wrapper entries and calls the typed copy API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyInputs } from './fuzz-inputs.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_inputs::{
    SnapshotEntry,
    copy_inputs,
};
/// What:
///  `Value` is the parsed JSON fixture document.
/// Why:
///  Captured trees and expected manifests are JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `fs` creates fixture parents and `Path` names disposable folders.
/// Why:
///  Each copy case writes its fixture source and wrapper entries under a build-folder scratch root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile, symlink } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Bring the shared fixture helpers into this test module.
/// Why:
///  `fuzz_options_fixture_support` materializes trees and reads copied manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, boolean, field, join_components, load_fixture, manifest_of, materialize_tree, path_text, placeholders, string, strings } from './support';
/// ```
use crate::fuzz_options_support::{
    array,
    boolean,
    field,
    join_components,
    load_fixture,
    manifest_of,
    materialize_tree,
    path_text,
    placeholders,
    string,
    strings,
};

/// What:
///  The committed copy input fixture document.
/// Why:
///  It holds the wrapper path list,
///  the fuzz input tree and four copy cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/fuzz-plan-inputs/copy-inputs.json'));
/// ```
const COPY_FIXTURE: &str = include_str!("../../fixtures/fuzz-plan-inputs/copy-inputs.json");

/// What:
///  `write_wrapper_fixture` creates the captured disposable wrapper tree entries under a fake package folder.
/// Why:
///  Successful copies use these files and the relative symlink in the jsonc fixture folder;
///  missing entries are listed in the case input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeWrapperFixture(fakeRoot: string, relativePaths: string[], missing: string[]): Promise<void> { ... }
/// ```
fn write_wrapper_fixture(
    fake_root: &Path,
    relative_paths: &[String],
    missing: &[String],
) {
    for relative in relative_paths {
        if missing.contains(relative) {
            continue;
        }
        // What: `destination` is the wrapper entry path below the fake package folder.
        // Why:  The copy fixture mirrors the real package-relative layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const destination = join(fakeRoot, 'package', relative);
        // ```
        let destination: PathBuf = fake_root.join("package").join(relative);
        if relative == "jsonc-edit/core-rust/src" {
            if let Err(error) = fs::create_dir_all(&destination) {
                panic!(
                    "create wrapper fixture folder {}: {error}",
                    path_text(&destination)
                );
            }
            // What: `module_file` is the file inside the fixture's src folder.
            // Why:  The manifest checks a copied directory and a relative link inside it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const moduleFile = join(destination, 'module.rs');
            // ```
            let module_file: PathBuf = destination.join("module.rs");
            if let Err(error) = fs::write(&module_file, format!("wrapper:{relative}\n")) {
                panic!(
                    "write wrapper fixture file {}: {error}",
                    path_text(&module_file)
                );
            }
            if let Err(error) =
                std::os::unix::fs::symlink("module.rs", destination.join("relative-link"))
            {
                panic!("create wrapper fixture symlink: {error}");
            }
            continue;
        }
        if let Some(parent) = destination.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            panic!(
                "create wrapper fixture parent {}: {error}",
                path_text(parent)
            );
        }
        if let Err(error) = fs::write(&destination, format!("wrapper:{relative}\n")) {
            panic!(
                "write wrapper fixture file {}: {error}",
                path_text(&destination)
            );
        }
        if let Err(error) = fs::set_permissions(
            &destination,
            <fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o644),
        ) {
            panic!(
                "set wrapper fixture mode {}: {error}",
                path_text(&destination)
            );
        }
    }
}

/// What:
///  `copy_input_cases_match_captured_outcomes` replays accepted and rejected copy cases.
/// Why:
///  A missing wrapper entry,
///  a missing fuzz input,
///  a changed mode or a rewritten symlink would fail this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) { ... }
/// ```
#[test]
fn copy_input_cases_match_captured_outcomes() {
    let fixture: Value = load_fixture(COPY_FIXTURE);
    let relative_paths: Vec<String> = strings(field(&fixture, "wrapperRelativePaths"));
    let cases: &[Value] = array(field(&fixture, "cases"));
    assert!(!cases.is_empty(), "fixture holds copy cases");
    // What: `scratch_parent` is the build folder holding disposable case trees.
    // Why:  The repository keeps scratch out of `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratchParent = CargoTargetTmpDir;
    // ```
    let scratch_parent: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for case in cases {
        // What: `case_id` names the captured copy case.
        // Why:  Each case writes its own disposable source and context folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const caseId = testCase.id;
        // ```
        let case_id: &str = string(field(case, "id"));
        let scratch = match tempfile::Builder::new()
            .prefix(case_id)
            .tempdir_in(scratch_parent)
        {
            Ok(scratch) => scratch,
            Err(error) => panic!("create scratch for {case_id}: {error}"),
        };
        // What: `fake_root` corresponds to `<root>` in the captured case errors and targets.
        // Why:  The fixture normalizes that disposable root to `<root>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fakeRoot = scratch.path();
        // ```
        let fake_root: &Path = scratch.path();
        let input: &Value = field(case, "input");
        let missing_wrapper: Vec<String> = strings(field(input, "missingWrapper"));
        let missing_fuzz: Vec<String> = strings(field(input, "missingFuzz"));
        // What: `source_dir` is the disposable cli.fuzz source folder.
        // Why:  copy_inputs reads the named input entries from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sourceDir = join(fakeRoot, 'source');
        // ```
        let source_dir: PathBuf = join_components(fake_root, "source");
        // What: `context_dir` is the disposable build context folder.
        // Why:  Copies land there and the accepted case reads the whole tree back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contextDir = join(fakeRoot, 'context');
        // ```
        let context_dir: PathBuf = join_components(fake_root, "context");
        // Filter the fuzz fixture tree by the case's missing top-level entries.
        let filtered_entries: Vec<Value> = array(field(input, "fuzzSourceTree"))
            .iter()
            .filter(|entry| {
                return !missing_fuzz.contains(&String::from(
                    string(field(entry, "path"))
                        .split('/')
                        .next()
                        .unwrap_or_default(),
                ));
            })
            .cloned()
            .collect();
        materialize_tree(&source_dir, &filtered_entries);
        write_wrapper_fixture(fake_root, &relative_paths, &missing_wrapper);
        let wrapper_entries: Vec<SnapshotEntry> = relative_paths
            .iter()
            .map(|relative| {
                return SnapshotEntry {
                    from: fake_root.join("package").join(relative),
                    to: context_dir.join("package").join(relative),
                };
            })
            .collect();
        let result = copy_inputs(&source_dir, &context_dir, &wrapper_entries);
        let outcome: &Value = field(case, "outcome");
        let accepted: bool = boolean(field(outcome, "ok"));
        if accepted {
            // What: `manifest` is the complete sorted copy tree read back from disk.
            // Why:  It compares every file,
            //  folder,
            //  mode,
            //  content and symlink target with the captured manifest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const manifest = await manifestOf(contextDir, fakeRoot);
            // ```
            if let Err(error) = result {
                panic!("{case_id} should copy successfully, got {error}");
            }
            let manifest: Vec<Value> = manifest_of(&context_dir, fake_root);
            assert_eq!(
                manifest,
                array(field(outcome, "manifest")).to_vec(),
                "{case_id}"
            );
        } else {
            // What: `error` is the typed copy refusal.
            // Why:  The expected error keeps the TypeScript class name and sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let error;
            // try { await copyInputs(...); } catch (caught) { error = caught; }
            // ```
            let error = match result {
                Ok(()) => panic!("{case_id} should be rejected"),
                Err(error) => error,
            };
            let expected_error: &Value = field(outcome, "error");
            assert_eq!(
                error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            let expected_message: String =
                placeholders(string(field(expected_error, "message")), fake_root, None);
            assert_eq!(error.to_string(), expected_message, "{case_id}");
        }
    }
}
