//! Controls of the records a hand-over writes beside a worktree's registration:
//! the comparison one worktree is proved against stands once,
//! and a second command of the repository that hands the same removal over
//! keeps the reading the first one wrote instead of failing on a file that is already there.

use super::*;
// What:     `use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;` imports the program's own way of making a
//           fixture directory for one control.
// Why:      The test folders library is a package of its own since the lift of 6c3bcdfad4, and the
//           program's wrapper is the one way a control here makes a fixture, so that the run's
//           statements reach the library before the directory is made.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fixture } from '../testing/test_support';
// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;

/// What:
///  One registration and the worktree two commands of one repository prove.
/// Why:
///  The record lives beside the registration,
///  and the worktree the record is about is what the identity record names,
///  so a control needs both places to be real directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handed = { registration: string; worktree: string; firstCheckout: string; secondCheckout: string };
/// ```
struct Handed {
    /// The registration the records stand beside.
    registration: PathBuf,
    /// The worktree the removal is about.
    worktree: PathBuf,
    /// The checkout the first command's proof was made from.
    first_checkout: PathBuf,
    /// The checkout the second command's proof was made from.
    second_checkout: PathBuf,
}

/// What:
///  A registration,
///  a worktree and the two checkouts two commands run in,
///  all of them real directories under one fixture.
/// Why:
///  A comparison is a path a later command reads back,
///  so the control compares what the record holds with the path each command was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneRegistrationAndTwoCheckouts(name: string): Handed;
/// ```
fn one_registration_and_two_checkouts(name: &str) -> Handed {
    let root: PathBuf = fixture(name);
    let registration: PathBuf = root.join(".git").join("worktrees").join("a-worktree");
    let worktree: PathBuf = root.join(".claude").join("worktrees").join("a-worktree");
    let first_checkout: PathBuf = root.join("the-checkout-of-the-first-command");
    let second_checkout: PathBuf = root.join("the-checkout-of-the-second-command");
    for folder in [
        registration.as_path(),
        worktree.as_path(),
        first_checkout.as_path(),
        second_checkout.as_path(),
    ] {
        std::fs::create_dir_all(folder).expect("a folder of the fixture");
    }
    return Handed {
        registration,
        worktree,
        first_checkout,
        second_checkout,
    };
}

/// What:
///  The comparison a second command writes keeps the first command's reading,
///  and the call answers success rather than the system's `File exists`.
/// Why:
///  This is the state round
///  `git-policy-cli-four-items-leave-the-merge-and-lock-files-that-the-other-folder-reads-and-two-pairs-end`
///  met on 2026-12-08,
///  where the wrapper refused a hand-over of another round's landed
///  worktree with a sentence about a file it could not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const where = oneRegistrationAndTwoCheckouts('two-commands-keep-the-first-comparison');
/// record(where.registration, where.worktree, where.firstCheckout);
/// record(where.registration, where.worktree, where.secondCheckout); // throws on the code this guards
/// expect(comparedWithOf(where.registration)).toBe(where.firstCheckout);
/// ```
#[test]
fn the_second_command_keeps_the_comparison_the_first_one_recorded() {
    let where_the_records_stand: Handed =
        one_registration_and_two_checkouts("two-commands-keep-the-first-comparison");
    record_what_the_service_compares(
        where_the_records_stand.registration.as_path(),
        where_the_records_stand.worktree.as_path(),
        Some(where_the_records_stand.first_checkout.as_path()),
    )
    .expect("the first command writes its comparison");
    record_what_the_service_compares(
        where_the_records_stand.registration.as_path(),
        where_the_records_stand.worktree.as_path(),
        Some(where_the_records_stand.second_checkout.as_path()),
    )
    .expect("a second command's comparison keeps the reading that stands rather than failing");
    let recorded: Option<PathBuf> =
        compared_with_of(where_the_records_stand.registration.as_path());
    assert_eq!(
        recorded,
        Some(where_the_records_stand.first_checkout.clone()),
        "one worktree has one comparison, and the first command's proof is the one the service reads"
    );
}

/// What:
///  Two hand-overs of one worktree with the same checkout write one record and answer success.
/// Why:
///  A sweep that runs twice over one worktree writes the same facts,
///  and a file left as it is costs no write and no change of anything the record is keyed by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record(reg, worktree, checkout); record(reg, worktree, checkout); // no throw, one file
/// ```
#[test]
fn the_same_comparison_twice_is_one_record() {
    let where_the_records_stand: Handed =
        one_registration_and_two_checkouts("the-same-comparison-twice");
    for _attempt in 0..2 {
        record_what_the_service_compares(
            where_the_records_stand.registration.as_path(),
            where_the_records_stand.worktree.as_path(),
            Some(where_the_records_stand.first_checkout.as_path()),
        )
        .expect("one comparison twice is one record");
    }
    let recorded: Option<PathBuf> =
        compared_with_of(where_the_records_stand.registration.as_path());
    assert_eq!(
        recorded,
        Some(where_the_records_stand.first_checkout.clone()),
        "the record holds the one comparison both commands made"
    );
}

/// What:
///  The identity record still names the two directories the record was written for.
/// Why:
///  The identity tells the worktree the proof was made for from one a person added at the same path,
///  and a change to the two records' writes may not leave it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(identityRecorded(reg)).toBe(identityStandingThere(worktree, reg));
/// ```
#[test]
fn the_identity_of_the_two_directories_is_recorded_with_the_comparison() {
    let where_the_records_stand: Handed =
        one_registration_and_two_checkouts("the-identity-is-written");
    record_what_the_service_compares(
        where_the_records_stand.registration.as_path(),
        where_the_records_stand.worktree.as_path(),
        Some(where_the_records_stand.first_checkout.as_path()),
    )
    .expect("the hand-over writes its two records");
    assert_eq!(
        identity_recorded(where_the_records_stand.registration.as_path()),
        Some(
            identity_standing_there(
                where_the_records_stand.worktree.as_path(),
                where_the_records_stand.registration.as_path()
            )
            .expect("both directories are present")
        ),
        "the identity names the registration and the worktree root the record is about"
    );
}

/// A transient stat failure cannot make two missing identities equal.
/// A request without a worktree must leave no identity for a later retry.
#[test]
fn a_missing_directory_never_becomes_the_identity_of_a_removal() {
    let places = one_registration_and_two_checkouts("missing-removal-identity");
    std::fs::remove_dir(&places.worktree).expect("the disposable empty target goes");
    record_what_the_service_compares(&places.registration, &places.worktree, None)
        .expect_err("a missing target must not be recorded");
    assert!(identity_recorded(&places.registration).is_none());
}

/// A registration can be replaced with another folder on a reused inode.
/// The birth stamp belongs to the registration even for a snapshot target.
#[cfg(target_os = "linux")]
#[test]
fn a_removal_record_keeps_the_birth_of_the_registration_when_available() {
    let places = one_registration_and_two_checkouts("registration-birth-in-removal");
    let registration = places.registration.as_path();
    record_what_the_service_compares(registration, &places.worktree, None)
        .expect("the removal identity is recorded");
    let facts = std::fs::metadata(registration).expect("the registration");
    if let Ok(birth) = facts.created() {
        let elapsed = birth
            .duration_since(std::time::UNIX_EPOCH)
            .expect("creation since epoch");
        let suffix = format!(":{}:{}", elapsed.as_secs(), elapsed.subsec_nanos());
        let identity = identity_recorded(registration).expect("the saved identity");
        let first = identity.split_once(' ').expect("both identities").0;
        assert!(
            first.ends_with(suffix.as_str()),
            "the registration identity {first} should end in its own birth stamp {suffix}"
        );
    }
}
