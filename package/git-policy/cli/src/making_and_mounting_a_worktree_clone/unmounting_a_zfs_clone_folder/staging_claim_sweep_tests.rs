//! What:
//!  A repository's staging pass selects only its own canonical claims.
//! Why:
//!  Unknown names and one retained folder must not prevent other recoveries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.deepEqual(settled, [first, second]);
//! ```

use super::super::staging_claim::CLAIM_FOLDER;
use super::super::staging_folder_name::{
    staging_claim_name,
    staging_folder_name,
};
use super::{
    CleanupOutcome,
    DatasetGuid,
    put_the_notices_before_the_removals_own_lines,
    report_claims,
    report_staging_after_removal,
};
use std::ffi::OsString;
use std::path::Path;

/// A command for this repository cannot create a cache or claim directory
/// to discover that there is nothing to recover.
#[test]
fn no_claims_means_no_output_or_directory_creation() {
    let common=monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staging-sweep-absent");
    std::fs::create_dir_all(&common).expect("the common directory");
    let guid = DatasetGuid::parse("565").expect("the requested clone");
    let original = "the clone was removed";
    let mut answer = String::from(original);
    report_staging_after_removal(&common, guid, &mut answer);
    assert_eq!(answer, original);
    assert!(
        std::fs::read_dir(&common)
            .expect("the unchanged directory")
            .next()
            .is_none()
    );
}

/// A stale temporary and a non-UTF-8 entry cannot select a path.
/// Refusing one live claim leaves the following two independent claims eligible.
/// The clone being removed keeps its own notice naming its folder,
/// and every other entry of the repository is one counted line naming the doctor command.
#[test]
fn only_canonical_claims_reach_settlement_and_kept_claims_do_not_stop_it() {
    use std::os::unix::ffi::OsStringExt;
    let [first, second, last] =
        ["401", "402", "403"].map(|text| return DatasetGuid::parse(text).expect("a clone GUID"));
    let entries = vec![
        OsString::from(staging_claim_name(last)),
        OsString::from(format!("{}.tmp", staging_claim_name(first))),
        OsString::from(staging_claim_name(first)),
        OsString::from_vec(vec![u8::MAX]),
        OsString::from(staging_folder_name(first)),
        OsString::from(staging_claim_name(second)),
    ];
    let mut seen = Vec::new();
    let lines = report_claims(entries, first, |guid| {
        seen.push(guid);
        if guid == first {
            return CleanupOutcome::Kept {
                step: String::from("owner"),
                said: String::from("another live command"),
            };
        }
        if guid == second {
            return CleanupOutcome::ReleasedNoFolder;
        }
        return CleanupOutcome::Removed {
            record: true,
            claim: true,
        };
    });
    assert_eq!(seen, [first, second, last]);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].contains("other staging entries of this repository (5)")
            && lines[0].contains("`git monochromatic-git-policy-cli doctor`"),
        "every other entry is one line with its count and the doctor command: {lines:?}"
    );
    assert!(
        !lines[0].contains(&staging_folder_name(second))
            && !lines[0].contains(&staging_folder_name(last)),
        "the other clones' folders are not named: {lines:?}"
    );
    assert!(
        lines[1].contains(&staging_folder_name(first)) && lines[1].contains("another live command"),
        "the clone being removed keeps its own notice with its folder last: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .all(|line| return !line.contains("unrecognized staging entry")),
        "an unrecognized entry is counted beside the others: {lines:?}"
    );
}

/// Each outcome for the clone being removed names its folder,
/// and a repository holding only another clone's claim reports that claim's count alone.
#[test]
fn the_notice_of_the_clone_being_removed_names_its_folder_for_every_outcome() {
    let guid = DatasetGuid::parse("404").expect("a clone GUID");
    let own = vec![OsString::from(staging_claim_name(guid))];
    let removed = report_claims(own.clone(), guid, |_| {
        return CleanupOutcome::Removed {
            record: true,
            claim: true,
        };
    });
    assert_eq!(removed.len(), 1, "{removed:?}");
    assert!(
        removed[0].contains("Git removed the empty staging folder")
            && removed[0].contains(&staging_folder_name(guid)),
        "{removed:?}"
    );
    let released = report_claims(own, guid, |_| return CleanupOutcome::ReleasedNoFolder);
    assert_eq!(released.len(), 1, "{released:?}");
    assert!(
        released[0].contains("Git released the claim")
            && released[0].contains(&staging_folder_name(guid)),
        "{released:?}"
    );
    let other = DatasetGuid::parse("405").expect("a clone GUID");
    let only_others = report_claims(
        vec![OsString::from(staging_claim_name(other))],
        guid,
        |_| {
            return CleanupOutcome::Kept {
                step: String::from("owner"),
                said: String::from("another live command"),
            };
        },
    );
    assert_eq!(only_others.len(), 1, "{only_others:?}");
    assert!(
        only_others[0].contains("other staging entries of this repository (1)")
            && only_others[0].contains("`git monochromatic-git-policy-cli doctor`"),
        "{only_others:?}"
    );
}

/// The notices stand above the removal's own lines,
/// and no notice leaves them unchanged.
#[test]
fn staging_notices_stand_before_the_removals_own_reason() {
    let mut lines = String::from("the removal stopped before its first destroy");
    put_the_notices_before_the_removals_own_lines(
        &[
            String::from("Git checked other staging entries of this repository (2)"),
            String::from("Git kept staging evidence for one"),
        ],
        &mut lines,
    );
    assert_eq!(
        lines,
        "Git checked other staging entries of this repository (2)\nGit kept staging evidence for one\nthe removal stopped before its first destroy"
    );
    let mut empty = String::new();
    put_the_notices_before_the_removals_own_lines(&[String::from("only notice")], &mut empty);
    assert_eq!(empty, "only notice");
    let mut unchanged = String::from("the clone was removed");
    put_the_notices_before_the_removals_own_lines(&[], &mut unchanged);
    assert_eq!(unchanged, "the clone was removed");
}

/// A cleanup that could not list the claims still puts its notice before the refusal's reason.
#[test]
fn a_failed_staging_pass_keeps_the_refusal_reason_last() {
    let common =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("staging-sweep-refusal-last");
    let first = Path::new(CLAIM_FOLDER)
        .components()
        .next()
        .expect("the claim folder has one component above its leaf");
    std::fs::write(common.join(first.as_os_str()), b"not a folder")
        .expect("a regular file blocks the staging folder path");
    let guid = DatasetGuid::parse("406").expect("a clone GUID");
    let reason = "the removal stopped before its first destroy";
    let mut answer = String::from(reason);
    report_staging_after_removal(&common, guid, &mut answer);
    assert!(
        answer.starts_with("Git left the staging claims under"),
        "{answer}"
    );
    assert!(
        answer.contains("`git monochromatic-git-policy-cli doctor`"),
        "{answer}"
    );
    assert_eq!(answer.lines().last(), Some(reason), "{answer}");
}
