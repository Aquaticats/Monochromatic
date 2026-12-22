//! What:
//!  Replays `fixtures/fuzz-plan-inputs/source-file-of-module.json` against module file discovery.
//! Why:
//!  Nested files,
//!  duplicate and absent names,
//!  symlinks and the unreadable folder refusal must keep the TypeScript result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.equal(await sourceFileOfModule(testCase.input), testCase.outcome);
//! ```

/// What:
///  `fuzz_options_source_file` holds the stateless and cached module finders under replay.
/// Why:
///  The fixture checks discovery and refusals,
///  and a separate control checks the finder cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FuzzSourceFileFinder, source_file_of_module } from './source-file-of-module.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_source_file::{
    FuzzSourceFileFinder,
    source_file_of_module,
};
/// What:
///  `Value` is the parsed JSON fixture document.
/// Why:
///  Captured trees and expected paths are read from JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `fs` and `Path` create the cache-control files under a disposable tree.
/// Why:
///  The cache control adds a duplicate file after the first lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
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
///  `fuzz_options_fixture_support` materializes trees and reads fixture fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, boolean, field, load_fixture, materialize_tree, path_text, string } from './support';
/// ```
use crate::fuzz_options_support::{
    array,
    boolean,
    field,
    load_fixture,
    materialize_tree,
    path_text,
    string,
};

/// What:
///  The committed module file discovery fixture document.
/// Why:
///  It holds accepted paths and refusal messages for absent,
///  duplicate and unreadable cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/fuzz-plan-inputs/source-file-of-module.json'));
/// ```
const SOURCE_FILE_FIXTURE: &str = include_str!("../../fixtures/fuzz-plan-inputs/source-file-of-module.json");

/// What:
///  `normalize_message` applies the two documented normalizations to a source file refusal.
/// Why:
///  The fixture replaces the disposable root with `<root>` and Node's system error text with `<scandir-error>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeMessage(message: string, treeRoot: string): string {
///   const rooted = message.replaceAll(treeRoot, '<root>');
///   const marker = 'so the module cannot be found: ';
///   const at = rooted.indexOf(marker);
///   return at < 0 ? rooted : rooted.slice(0, at + marker.length) + '<scandir-error>';
/// }
/// ```
fn normalize_message(
    message: &str,
    tree_root: &Path,
) -> String {
    // What: `rooted` replaces the disposable tree root path with `<root>`.
    // Why:  The fixture never stores a capture-time root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rooted = message.replaceAll(pathText(treeRoot), '<root>');
    // ```
    let rooted: String = message.replace(&path_text(tree_root), "<root>");
    // What: `marker` is the prefix ending before the OS error text.
    // Why:  Only the text after this marker is normalized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = 'so the module cannot be found: ';
    // ```
    let marker: &str = "so the module cannot be found: ";
    return match rooted.find(marker) {
        Some(at) => {
            let end: usize = at + marker.len();
            return format!("{}<scandir-error>", &rooted[..end]);
        }
        None => rooted,
    };
}

/// What:
///  `source_file_cases_match_captured_outcomes` replays every accepted and rejected lookup.
/// Why:
///  A changed file selection or refusal sentence fails this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) { ... }
/// ```
#[test]
fn source_file_cases_match_captured_outcomes() {
    let fixture: Value = load_fixture(SOURCE_FILE_FIXTURE);
    let cases: &[Value] = array(field(&fixture, "cases"));
    assert!(!cases.is_empty(), "fixture holds source-file cases");
    // What: `scratch_parent` is the build folder holding disposable crate trees.
    // Why:  The repository keeps scratch out of `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratchParent = CargoTargetTmpDir;
    // ```
    let scratch_parent: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for case in cases {
        // What: `case_id` names the captured source-file case.
        // Why:  Each case builds its own tree and reports failures by name.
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
        // What: `tree_root` is the disposable crate tree root.
        // Why:  The fixture materializes crate files below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const treeRoot = scratch.path();
        // ```
        let tree_root: &Path = scratch.path();
        let input: &Value = field(case, "input");
        materialize_tree(tree_root, array(field(input, "files")));
        let crate_name: &str = string(field(input, "crate"));
        let module: &str = string(field(input, "module"));
        let result = source_file_of_module(tree_root, crate_name, module);
        let outcome: &Value = field(case, "outcome");
        let accepted: bool = boolean(field(outcome, "ok"));
        if accepted {
            // What: `found` is the discovered path relative to the tree root.
            // Why:  The expected path must be independent of the disposable root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = await sourceFileOfModule({ root: treeRoot, crate, module });
            // ```
            let found = match result {
                Ok(found) => found,
                Err(error) => panic!("{case_id} should find a file, got {error}"),
            };
            assert_eq!(
                found,
                string(field(outcome, "value")),
                "{case_id}"
            );
        } else {
            // What: `error` is the typed discovery refusal.
            // Why:  The expected name and normalized message must match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let error;
            // try { await sourceFileOfModule(...); } catch (caught) { error = caught; }
            // ```
            let error = match result {
                Ok(found) => panic!("{case_id} should fail, found {found}"),
                Err(error) => error,
            };
            let expected_error: &Value = field(outcome, "error");
            assert_eq!(
                error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            let expected_message: &str = string(field(expected_error, "message"));
            assert_eq!(
                normalize_message(&error.to_string(), tree_root),
                expected_message,
                "{case_id}"
            );
        }
    }
}

/// What:
///  `finder_keeps_the_first_walk_for_one_crate` checks the cached finder behavior.
/// Why:
///  TypeScript remembers each tree and crate's file list,
///  so a later duplicate file is not seen by the same cached lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finder = new FuzzSourceFileFinder(); expect(await finder.find(...)).toBe('.../a.rs'); add duplicate; expect(await finder.find(...)).toBe('.../a.rs');
/// ```
#[test]
fn finder_keeps_the_first_walk_for_one_crate() {
    // What: `scratch_parent` is the build folder holding this disposable tree.
    // Why:  The repository keeps scratch out of `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratchParent = CargoTargetTmpDir;
    // ```
    let scratch_parent: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let scratch = match tempfile::Builder::new()
        .prefix("finder-cache-")
        .tempdir_in(scratch_parent)
    {
        Ok(scratch) => scratch,
        Err(error) => panic!("create finder scratch: {error}"),
    };
    // What: `tree_root` is the disposable crate tree root.
    // Why:  The finder walks its crate's src folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const treeRoot = scratch.path();
    // ```
    let tree_root: &Path = scratch.path();
    // What: `crate_name` is the crate folder used by both lookups.
    // Why:  The cache key is the tree root and crate folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateName = 'package/git-policy/cli';
    // ```
    let crate_name: &str = "package/git-policy/cli";
    // What: `src_folder` is the crate's source folder below the tree root.
    // Why:  The test writes two files named a.rs at different depths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const srcFolder = join(treeRoot, crateName, 'src');
    // ```
    let src_folder: PathBuf = tree_root.join(crate_name).join("src");
    if let Err(error) = fs::create_dir_all(&src_folder) {
        panic!("create crate src folder: {error}");
    }
    if let Err(error) = fs::write(src_folder.join("a.rs"), "") {
        panic!("write first module file: {error}");
    }
    let mut finder = FuzzSourceFileFinder::new();
    assert_eq!(
        finder.source_file_of_module(tree_root, crate_name, "a"),
        Ok(String::from("package/git-policy/cli/src/a.rs"))
    );
    // What: `nested` holds a second file with the same module name.
    // Why:  A fresh walk must see both files while the cached finder keeps its first list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nested = join(srcFolder, 'nested');
    // ```
    let nested: PathBuf = src_folder.join("nested");
    if let Err(error) = fs::create_dir_all(&nested) {
        panic!("create nested module folder: {error}");
    }
    if let Err(error) = fs::write(nested.join("a.rs"), "") {
        panic!("write second module file: {error}");
    }
    assert_eq!(
        finder.source_file_of_module(tree_root, crate_name, "a"),
        Ok(String::from("package/git-policy/cli/src/a.rs"))
    );
    assert_eq!(
        finder
            .source_file_of_module(tree_root, crate_name, "absent")
            .expect_err("absent module is refused")
            .to_string(),
        "The crate package/git-policy/cli holds 0 source files named absent.rs, so no one file can be read: "
    );
    let fresh = source_file_of_module(tree_root, crate_name, "a");
    match fresh {
        Err(error) => assert_eq!(
            error.to_string(),
            "The crate package/git-policy/cli holds 2 source files named a.rs, so no one file can be read: package/git-policy/cli/src/a.rs, package/git-policy/cli/src/nested/a.rs"
        ),
        Ok(found) => panic!("fresh lookup should refuse duplicates, found {found}"),
    }
}
