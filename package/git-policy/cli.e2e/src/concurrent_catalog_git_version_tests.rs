//! What:
//!  Captured-fixture controls for Git version comparison and replay plumbing skips.
//! Why:
//!  Every catalog skip decision depends on these two pure functions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('compareVersions'), describe('replayPlumbingSkip')
//! ```

use super::{
    REPLAY_PLUMBING_GIT,
    ReplayPlumbingDependency,
    ReplayPlumbingSkip,
    comparison_text,
    replay_plumbing_skip,
};
use serde_json::Value;

/// What:
///  Read the committed behavior fixture document.
/// Why:
///  One fixture holds the captured comparison and skip cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('behavior-cases.json', 'utf8'));
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/behavior-cases.json"
    ))
    .expect("the concurrent catalog behavior fixture is JSON");
}

/// What:
///  Convert a fixture dependency word to the typed enum.
/// Why:
///  Captured rows name the three TypeScript union members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.replayPlumbing as ReplayPlumbingDependency
/// ```
fn dependency(word: &str) -> ReplayPlumbingDependency {
    return match word {
        "absent" => ReplayPlumbingDependency::Absent,
        "required" => ReplayPlumbingDependency::Required,
        "unused" => ReplayPlumbingDependency::Unused,
        other => panic!("unknown replay plumbing dependency {other}"),
    };
}

/// What:
///  Check the exported replay-plumbing Git bound against the capture.
/// Why:
///  The skip messages spell this release exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(REPLAY_PLUMBING_GIT).toBe(fixture.constants.REPLAY_PLUMBING_GIT);
/// ```
#[test]
fn replay_plumbing_release_matches_captured_constant() {
    let root: Value = fixture();
    let expected: &str = root["constants"]["REPLAY_PLUMBING_GIT"]
        .as_str()
        .expect("the captured release is a string");
    assert_eq!(REPLAY_PLUMBING_GIT, expected);
}

/// What:
///  Check every captured dotted-version comparison.
/// Why:
///  The grid covers numeric parts,
///  extra parts,
///  empty parts,
///  non-numeric text and leading zeros.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.compareVersions) expect(String(compareVersions(row))).toBe(row.result);
/// ```
#[test]
fn compare_versions_matches_every_captured_case() {
    let root: Value = fixture();
    let rows: &Vec<Value> = root["compareVersions"]
        .as_array()
        .expect("compareVersions rows are a list");
    for row in rows {
        let left: &str = row["left"].as_str().expect("left version is text");
        let right: &str = row["right"].as_str().expect("right version is text");
        let expected: &str = row["result"].as_str().expect("result text is recorded");
        assert_eq!(
            comparison_text(left, right),
            expected,
            "compareVersions({left:?}, {right:?})"
        );
    }
}

/// What:
///  Check every captured replay-plumbing skip outcome.
/// Why:
///  Both skip sentences and the fits result must match for all three dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.replayPlumbingSkip) expect(replayPlumbingSkip(row)).toEqual(...);
/// ```
#[test]
fn replay_plumbing_skip_matches_every_captured_case() {
    let root: Value = fixture();
    let rows: &Vec<Value> = root["replayPlumbingSkip"]
        .as_array()
        .expect("skip rows are a list");
    for row in rows {
        let dependency_word: &str = row["replayPlumbing"]
            .as_str()
            .expect("dependency is text");
        let version: &str = row["gitVersion"]
            .as_str()
            .expect("git version is text");
        let fits: bool = row["fits"]
            .as_bool()
            .expect("fits is a boolean");
        let actual: ReplayPlumbingSkip = replay_plumbing_skip(dependency(dependency_word), version);
        if fits {
            assert_eq!(actual, ReplayPlumbingSkip::Fits, "{dependency_word} on {version:?}");
        } else {
            let reason: &str = row["reason"].as_str().expect("skip reason is text");
            assert_eq!(
                actual,
                ReplayPlumbingSkip::Skip(reason.to_owned()),
                "{dependency_word} on {version:?}"
            );
        }
    }
}
