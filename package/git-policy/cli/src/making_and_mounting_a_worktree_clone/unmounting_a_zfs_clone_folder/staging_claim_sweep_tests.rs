//! What:
//!  A repository's staging pass selects only its own canonical claims.
//! Why:
//!  Unknown names and one retained folder must not prevent other recoveries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.deepEqual(settled, [first, second]);
//! ```

use super::super::staging_folder_name::{
    staging_claim_name,
    staging_folder_name,
};
use super::{
    CleanupOutcome,
    DatasetGuid,
    report_claims,
    report_staging_after_removal,
};
use std::ffi::OsString;

/// A command for this repository cannot create a cache or claim directory
/// to discover that there is nothing to recover.
#[test]
fn no_claims_means_no_output_or_directory_creation() {
    let common=crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staging-sweep-absent");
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
/// Refusing
/// one live claim leaves the following two independent claims eligible.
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
    let count = entries.len();
    let mut seen = Vec::new();
    let lines = report_claims(entries, |guid| {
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
    assert_eq!(lines.len(), count);
    for notice in lines
        .iter()
        .filter(|line| return line.contains("unrecognized staging entry"))
    {
        assert!(
            notice.contains("`git monochromatic-git-policy-cli doctor`"),
            "{notice}"
        );
    }
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("another live command"))
    );
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("released the claim")
                && line.contains(&staging_folder_name(second)))
    );
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("removed the empty")
                && line.contains(&staging_folder_name(last)))
    );
}
