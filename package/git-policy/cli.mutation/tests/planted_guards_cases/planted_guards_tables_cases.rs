//! Replay the captured planted guard tables and stale-target checks.
//!
//! What:
//!  Checks the entry,
//!  commit and landing tables,
//!  their combined order,
//!  the actual wrapper source match and the synthetic allowed and rejected stale cases.
//! Why:
//!  A stale control or reordered table must fail before any campaign trusts it.

/// Import fixture readers and artifact helpers from the shared support module.
///
/// What:
///     The support helpers load fixtures,
///     read controls and materialize synthetic package trees.
///     Its sibling duplicating JSON readers here would repeat the replay harness.
/// Why:
///     table replay uses the same normalized fixture support as run replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { load_fixture, controls_of_value, ... } from './planted_guards_test_support.ts';
/// ```
use crate::planted_guards_test_support::{
    controls_of_value,
    controls_value,
    load_fixture,
    materialize,
    scratch,
    string_field,
};
/// Import the three captured table builders.
///
/// What:
///     The entry,
///     commit and landing builders return the Rust control rows.
///     Their sibling the combined function would not isolate each family table.
/// Why:
///     the fixture pins each family table and the combined order separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planted_entry_controls } from './planted_guards_entry_controls.ts';
/// ```
use git_policy_cli_mutation::planted_guards_commit_controls::planted_commit_controls;
/// Import the combined table builder.
///
/// What:
///     `planted_controls` returns all three families in spread order.
///     Its sibling comparing only each family would miss a wrong join order.
/// Why:
///     the campaign uses the combined list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planted_controls } from './planted_guards_controls.ts';
/// ```
use git_policy_cli_mutation::planted_guards_controls::planted_controls;
/// Import the entry table builder.
///
/// What:
///     `planted_entry_controls` returns the twelve entry and configuration rows.
///     Its sibling a static constant would not own `PlantedControl` text fields.
/// Why:
///     the fixture compares this family table first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedEntryControls
/// ```
use git_policy_cli_mutation::planted_guards_entry_controls::planted_entry_controls;
/// Import the landing table builder.
///
/// What:
///     `planted_landing_controls` returns the fifteen worktree-copy and post-commit rows.
///     Its sibling the combined table includes them at the end.
/// Why:
///     the fixture compares this family table last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedLandingControls
/// ```
use git_policy_cli_mutation::planted_guards_landing_controls::planted_landing_controls;
/// Import the stale-target checker under test.
///
/// What:
///     `stale_reasons` returns every reason a control no longer matches the source tree.
///     Its sibling a boolean would hide the exact reported sentence.
/// Why:
///     both the actual wrapper and synthetic stale cases compare its list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// staleReasons(packageDirectory, controls)
/// ```
use git_policy_cli_mutation::planted_guards_stale_check::stale_reasons;
/// Import the parsed JSON value type used for fixture comparisons.
///
/// What:
///     `Value` holds expected fixture arrays and strings.
///     Its sibling a Rust struct deserializer would add derive shapes mirroring the fixture.
/// Why:
///     the committed JSON oracle is compared as values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unknown
/// ```
use serde_json::Value;
/// Import borrowed and owned path types for the wrapper package directory and scratch roots.
///
/// What:
///     `Path` borrows one fixture path and `PathBuf` owns the wrapper source package path.
///     Its sibling a raw string path would not join platform components.
/// Why:
///     the stale checker reads filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string path
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Replay the captured family tables and the combined table order.
///
/// What:
///     Compares the Rust entry,
///     commit,
///     landing and combined controls with the committed fixture arrays.
///     Its sibling checking only names would ignore changed edit text or file paths.
/// Why:
///     every control field and its order is part of the campaign definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stale).toEqual([]);
/// ```
#[test]
fn planted_guards_fixture_matches_tables_and_order() {
    // What: Load the captured tables fixture.
    // Why:  It holds the durable table oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('tables');
    // ```
    let fixture: Value = load_fixture("tables");
    // What: Compare the entry table with its captured array.
    // Why:  Entry rows must keep their text and order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(controlsValue(plantedEntryControls)).toEqual(fixture.tables.entry);
    // ```
    assert_eq!(
        controls_value(planted_entry_controls().as_slice()),
        fixture["tables"]["entry"],
        "entry table differs from the captured fixture"
    );
    // What: Compare the commit table with its captured array.
    // Why:  Commit rows must keep their text and order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(controlsValue(plantedCommitControls)).toEqual(fixture.tables.commit);
    // ```
    assert_eq!(
        controls_value(planted_commit_controls().as_slice()),
        fixture["tables"]["commit"],
        "commit table differs from the captured fixture"
    );
    // What: Compare the landing table with its captured array.
    // Why:  Landing rows must keep their text and order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(controlsValue(plantedLandingControls)).toEqual(fixture.tables.landing);
    // ```
    assert_eq!(
        controls_value(planted_landing_controls().as_slice()),
        fixture["tables"]["landing"],
        "landing table differs from the captured fixture"
    );
    // What: Compare the combined table with its captured array.
    // Why:  The campaign uses the entry-then-commit-then-landing order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(controlsValue(plantedControls)).toEqual(fixture.tables.planted);
    // ```
    assert_eq!(
        controls_value(planted_controls().as_slice()),
        fixture["tables"]["planted"],
        "combined planted controls table differs from the captured fixture"
    );
}

/// Check all forty-five controls against the actual wrapper source on this revision.
///
/// What:
///     Runs the stale-target check over `package/git-policy/cli/src` and requires no stale reason.
///     Its sibling checking only synthetic files would miss a moved real guard.
/// Why:
///     the TypeScript unit test requires every control text once and every named test present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stale).toEqual([]);
/// ```
#[test]
fn every_control_replaces_text_that_occurs_exactly_once_and_names_a_test_that_exists() {
    // What: Load the captured tables fixture to confirm its recorded oracle.
    // Why:  The fixture records the empty stale list and TypeScript test identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('tables');
    // ```
    let fixture: Value = load_fixture("tables");
    // What: Build the wrapper package path from this package's manifest directory.
    // Why:  The source tree being checked is the sibling `cli` package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageDirectory = join(import.meta.dirname, '..', 'cli');
    // ```
    let package_directory: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("cli");
    // What: Run the stale check over the complete planted controls table.
    // Why:  It reports any missing file, match count or test name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = await staleReasons(packageDirectory, plantedControls);
    // ```
    let stale: Vec<String> = stale_reasons(
        package_directory.as_path(),
        planted_controls().as_slice(),
    )
    .expect("the wrapper source tree is readable");
    // What: Require no stale reason on this revision.
    // Why:  A stale target is a finding, not a skipped control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stale).toEqual([]);
    // ```
    assert_eq!(
        stale,
        Vec::<String>::new(),
        "all 45 planted controls must match once and name an existing test"
    );
    // What: Confirm the fixture records the empty stale oracle.
    // Why:  The capture on this revision reported no stale entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.stale).toEqual([]);
    // ```
    assert_eq!(fixture["stale"], Value::Array(Vec::new()));
    // What: Confirm the captured TypeScript test identity matches the port's mapping.
    // Why:  The replacement test keeps the real unit test name recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.unitTest.name).toBe('every control replaces text that occurs exactly once and names a test that exists');
    // ```
    assert_eq!(
        string_field(&fixture["unitTest"], "suite"),
        "plantedControls"
    );
    assert_eq!(
        string_field(&fixture["unitTest"], "name"),
        "every control replaces text that occurs exactly once and names a test that exists"
    );
}

/// Replay the captured allowed and rejected stale-target cases.
///
/// What:
///     Materializes each synthetic package tree and compares every reported reason.
///     Its sibling checking only the real tree would not prove each rejection branch.
/// Why:
///     a checker that returns no reasons must fail on the rejected case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const staleCase of fixture.staleCases) expect(await staleReasons(...)).toEqual(staleCase.expected);
/// ```
#[test]
fn stale_target_check_fixture_matches_allowed_and_rejected_cases() {
    // What: Load the tables fixture containing synthetic stale cases.
    // Why:  The cases pin allowed and rejected reason lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('tables');
    // ```
    let fixture: Value = load_fixture("tables");
    // What: Borrow the synthetic stale case list.
    // Why:  Every case runs in its own disposable package tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = fixture.staleCases;
    // ```
    let cases: &Vec<Value> = fixture["staleCases"]
        .as_array()
        .expect("tables fixture holds staleCases");
    // What: Require at least one synthetic case.
    // Why:  The fixture must keep both allowed and rejected checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(cases.length).toBeGreaterThan(0);
    // ```
    assert!(!cases.is_empty(), "stale fixture holds cases");
    // What: Visit each synthetic stale case in file order.
    // Why:  Each compares the complete reason array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const staleCase of cases) { ... }
    // ```
    for case in cases.iter() {
        // What: Read the case name for failure messages.
        // Why:  A mismatch must identify its case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = staleCase.name;
        // ```
        let name: String = string_field(case, "name");
        // What: Create a disposable package root for the synthetic tree.
        // Why:  The checker walks `root/src` and reads relative files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = scratch('stale-');
        // ```
        let root = scratch("stale-");
        // What: Materialize the case directories and files under the root.
        // Why:  The tree is the checker's input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // materialize(root.path, staleCase.input);
        // ```
        materialize(root.path(), &case["input"]);
        // What: Parse the case's control table.
        // Why:  The checker reports reasons for each row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const controls = controlsOf(staleCase.input.controls);
        // ```
        let controls = controls_of_value(&case["input"]["controls"]);
        // What: Run the stale checker over the synthetic tree.
        // Why:  Its reasons are compared with the captured oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await staleReasons(root.path, controls);
        // ```
        let actual: Vec<String> = stale_reasons(root.path(), controls.as_slice())
            .expect("synthetic package tree is readable");
        // What: Convert actual reasons into a fixture array value.
        // Why:  Both sides compare as JSON arrays of strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(staleCase.expected);
        // ```
        let actual_value: Value = Value::Array(
            actual
                .into_iter()
                .map(Value::String)
                .collect::<Vec<Value>>(),
        );
        assert_eq!(
            actual_value, case["expected"],
            "case {name}: stale reasons differ"
        );
    }
}
