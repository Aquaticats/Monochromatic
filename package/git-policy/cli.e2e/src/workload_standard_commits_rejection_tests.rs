//! What:
//!  Captured rejection workload state and setup controls.
//! Why:
//!  Rejected rows recreate their filesystem or process failure condition and verify partial state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured rejection rows replay
//! ```
use super::fixture_tests::run_fixture_case;
use super::test_support::fixture_support::{
    FixtureLayout,
    parse_fixture,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
pub(super) struct FixtureRejectionSetup {
    /// Directory replacement target or targets,
    /// empty when no filesystem replacement is needed.
    directories: Vec<&'static str>,
    /// Extra environment variables captured on invocations.
    pub(super) extra_env: BTreeMap<String, String>,
    /// Real-Git subcommand that exits 128.
    pub(super) fail_realgit: Option<&'static str>,
    /// Whether wrapper process starts refuse as missing.
    pub(super) missing_wrapper: bool,
}

/// What:
///  Build the typed rejection setup table for the seven captured rows.
/// Why:
///  Row order matches the committed `workload_rejections.json` capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setups = [ ... ];
/// ```
fn rejection_setups() -> Vec<FixtureRejectionSetup> {
    // What: Build a reusable empty environment map.
    // Why: Only the trace seed rejection rows carry extra environment switches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const empty = {};
    // ```
    let empty = BTreeMap::new();
    let mut fail_commit = BTreeMap::new();
    fail_commit.insert(
        String::from("CAPTURE_FAIL_REALGIT"),
        String::from("commit"),
    );
    let mut fail_push = BTreeMap::new();
    fail_push.insert(
        String::from("CAPTURE_FAIL_REALGIT"),
        String::from("push"),
    );
    return vec![
        FixtureRejectionSetup {
            directories: vec!["modified.txt"],
            extra_env: empty.clone(),
            fail_realgit: None,
            missing_wrapper: false,
        },
        FixtureRejectionSetup {
            directories: vec!["added.txt"],
            extra_env: empty.clone(),
            fail_realgit: None,
            missing_wrapper: false,
        },
        FixtureRejectionSetup {
            directories: Vec::new(),
            extra_env: empty.clone(),
            fail_realgit: None,
            missing_wrapper: true,
        },
        FixtureRejectionSetup {
            directories: vec!["one.txt", "two.txt", "tail.txt"],
            extra_env: empty.clone(),
            fail_realgit: None,
            missing_wrapper: false,
        },
        FixtureRejectionSetup {
            directories: Vec::new(),
            extra_env: fail_commit,
            fail_realgit: Some("commit"),
            missing_wrapper: false,
        },
        FixtureRejectionSetup {
            directories: vec![
                "w-0.txt",
                "w-1.txt",
                "w-2.txt",
                "w-3.txt",
                "w-4.txt",
                "w-5.txt",
                "w-6.txt",
                "w-7.txt",
            ],
            extra_env: empty.clone(),
            fail_realgit: None,
            missing_wrapper: false,
        },
        FixtureRejectionSetup {
            directories: Vec::new(),
            extra_env: fail_push,
            fail_realgit: Some("push"),
            missing_wrapper: false,
        },
    ];
}

/// What:
///  Apply one rejection setup to the fixture layout.
/// Why:
///  Directory replacements produce the captured EISDIR paths,
///  and missing-wrapper cases point PATH at the empty folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await setup.apply(layout);
/// ```
pub(super) fn apply_rejection_setup(
    setup: &FixtureRejectionSetup,
    layout: &mut FixtureLayout,
    root: &Path,
) {
    // What: Replace each listed relative file with an empty directory.
    // Why: Reading or writing that path then fails with directory OS errors like the capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of setup.directories) { await rm(join(worktree, path), { force: true }); await mkdir(join(worktree, path), { recursive: true }); }
    // ```
    for relative_path in &setup.directories {
        let absolute = layout.worktree.join(relative_path);
        match fs::remove_file(absolute.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("the fixture file is removed: {error}"),
        }
        fs::create_dir_all(absolute.as_path())
            .expect("the fixture directory replacement is created");
    }
    // What: Point the wrapper environment at the empty folder for missing-wrapper cases.
    // Why: The captured invocation environment holds that PATH when process start refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setup.missingWrapper) repository.wrapperEnv.PATH = join(root, 'emptybin');
    // ```
    if setup.missing_wrapper {
        layout.repository.wrapper_env.insert(
            String::from("PATH"),
            root.join("emptybin").to_string_lossy().into_owned(),
        );
    }
}

/// What:
///  Replay every captured rejection workload row through the public entry.
/// Why:
///  Failure paths must return errors and preserve partial ledger and worktree state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // workload rejection replay
/// ```
#[test]
fn captured_rejection_rows_match_public_entry() {
    // What: Parse the committed rejection fixture.
    // Why: Its rows hold expected errors,
    //  partial ledger records and invocation lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(await readFile('workload_rejections.json', 'utf8'));
    // ```
    let fixture: Value = parse_fixture(include_str!(
        "../fixtures/workload-standard-commits/workload_rejections.json"
    ));
    let rows = fixture["rows"].as_array().expect("rejection rows are a list");
    let setups = rejection_setups();
    assert_eq!(rows.len(), setups.len(), "one setup per captured rejection row");
    for (row, setup) in rows.iter().zip(setups.iter()) {
        run_fixture_case(row, Some(setup));
    }
}
