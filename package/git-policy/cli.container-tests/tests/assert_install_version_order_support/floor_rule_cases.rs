//! What:
//!  Checks the captured release floor answers and the Rust rule sentence that
//!  describes how the floor decides the root-mode check.
//! Why:
//!  The TypeScript test pins the floor rule in its source text and proves an
//!  unlisted newer release answers by its place;
//!  the Rust control does the same
//!  against the Rust release module without reading the TypeScript surface.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const steps = await readFile('native-install-steps-the-release-version.ts', 'utf8');
//! // expect(steps).toContain('The floor alone decides the skip');
//! // expect(steps).not.toContain('is added here when it is released');
//! ```

use super::captured_cases_fixture;
/// Import the release floor constants and comparison checks under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ROOT_MODES_FIRST_RELEASE, ROOT_MODES_RELEASES, releaseAnswersTheRootModes } from './native-install-steps.ts';
/// ```
use git_policy_cli_container_tests::installation_release_version::{
    ROOT_MODES_FIRST_RELEASE,
    ROOT_MODES_RELEASES,
    compare_releases,
    release_answers_the_root_modes,
};
/// Import `Ordering` for the equal,
/// older and newer floor outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Math.sign(compareReleases(...))
/// ```
use std::cmp::Ordering;
/// Import the JSON value tree for one captured floor answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON value
/// ```
use serde_json::Value;

/// What:
///  `rust_release_version_source` returns the Rust release module text the
///  document guard reads.
/// Why:
///  `include_str!` follows the module at compile time,
///  so the guard cannot drift
///  to another file and rebuilds when the enclosed rule text changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readFile(join(import.meta.dirname, 'native-install-steps-the-release-version.ts'), 'utf8');
/// ```
fn rust_release_version_source() -> &'static str {
    // `text` is the Rust release module compiled into the test binary.
    let text: &'static str = include_str!("../../src/installation_release_version.rs");
    return text;
}

/// What:
///  `the_floor_rule_is_documented_and_decides_unlisted_releases_by_their_place`
///  verifies every captured floor answer and the ported Rust rule sentence.
/// Why:
///  The floor alone decides whether an install checks the root modes;
///  the witness list and an older installed release must not replace that rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(releaseAnswersTheRootModes({ version: '0.6.1-alpha.46' })).toBe(true);
/// expect(releaseAnswersTheRootModes({ version: '0.6.1-alpha.99' })).toBe(true);
/// expect(steps).toContain('The floor alone decides the skip');
/// expect(steps).not.toContain('is added here when it is released');
/// ```
pub fn check_the_floor_rule_and_captured_answers() {
    // `fixture` owns the committed capture.
    let fixture: Value = captured_cases_fixture();
    // `floor` borrows the captured root-mode floor section.
    let floor: &Value = fixture
        .get("rootModeFloor")
        .expect("the fixture holds rootModeFloor");
    // `floor_version` is the captured first release that answers the words.
    let floor_version: &str = floor
        .get("floor")
        .and_then(Value::as_str)
        .expect("the floor section names its release");
    assert_eq!(floor_version, ROOT_MODES_FIRST_RELEASE);
    // `releases` borrows the captured witness release array.
    let releases: &Vec<Value> = floor
        .get("releases")
        .and_then(Value::as_array)
        .expect("the floor section holds its witness releases");
    // `listed_releases` collects the captured witness names as text.
    let mut listed_releases: Vec<&str> = Vec::new();
    for release in releases {
        // `release_name` is one witness release name.
        let release_name: &str = release
            .as_str()
            .expect("a witness release is text");
        listed_releases.push(release_name);
    }
    assert_eq!(
        ROOT_MODES_RELEASES.as_slice(),
        listed_releases.as_slice()
    );
    // `answers` borrows each captured floor answer row.
    let answers: &Vec<Value> = floor
        .get("answers")
        .and_then(Value::as_array)
        .expect("the floor section holds answer rows");
    // `saw_equal` records the release equal to the floor.
    let mut saw_equal: bool = false;
    // `saw_newer` records a release newer than the floor.
    let mut saw_newer: bool = false;
    // `saw_older` records a release older than the floor.
    let mut saw_older: bool = false;
    // `saw_unlisted` records an answer whose release is absent from the witness list.
    let mut saw_unlisted: bool = false;
    for answer in answers {
        // `version` is the release text of one captured row.
        let version: &str = answer
            .get("version")
            .and_then(Value::as_str)
            .expect("a floor answer names its version");
        // `expected_listed` is whether the TS witness list held this release.
        let expected_listed: bool = answer
            .get("listed")
            .and_then(Value::as_bool)
            .expect("a floor answer records list membership");
        // `expected_answers` is the TS answer for this release.
        let expected_answers: bool = answer
            .get("answers")
            .and_then(Value::as_bool)
            .expect("a floor answer records its boolean");
        // `actual_answers` is the Rust floor answer for the same release.
        let actual_answers: bool = release_answers_the_root_modes(version)
            .expect("the captured release is orderable");
        assert_eq!(
            actual_answers, expected_answers,
            "the floor answer for {version}"
        );
        assert_eq!(
            ROOT_MODES_RELEASES.contains(&version),
            expected_listed,
            "witness list membership for {version}"
        );
        // `order` orders this release against the captured floor.
        let order: Ordering = compare_releases(version, floor_version)
            .expect("the captured answer row is orderable");
        if order == Ordering::Equal {
            saw_equal = true;
        }
        if order == Ordering::Greater {
            saw_newer = true;
        }
        if order == Ordering::Less {
            saw_older = true;
        }
        if !expected_listed {
            saw_unlisted = true;
        }
    }
    assert!(saw_equal, "the capture holds the floor release itself");
    assert!(saw_newer, "the capture holds a newer release");
    assert!(saw_older, "the capture holds an older release");
    assert!(saw_unlisted, "the capture holds an unlisted release");
    // `rust_source` is the ported release module text.
    let rust_source: &str = rust_release_version_source();
    assert!(
        rust_source.contains("The captured rule is one comparison at or above the floor."),
        "the Rust release module states that the floor alone decides the comparison"
    );
    assert!(
        rust_source.contains("skipping the words check only before the floor."),
        "the Rust release module states that only releases before the floor skip the check"
    );
    assert!(
        !rust_source.contains("is added here when it is released"),
        "the Rust release module does not claim the witness list adds each release"
    );
}
