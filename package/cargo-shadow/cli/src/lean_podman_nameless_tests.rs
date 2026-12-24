//! The tests of what goes after a day:
//! an image that carries no name and a working container of a build that ended,
//! each weighed against the bar of the build folders;
//! and of what stays:
//! a named image within its seven days,
//! a volume within its seven days,
//! an image another one that stays is built on,
//! and every image while a build of this account runs.

use std::collections::HashSet;

use crate::lean_podman_cleanup::{
    Image,
    PodmanOutcome,
    Volume,
    clean_podman,
};
use crate::lean_policy::FOLDER_AGE_BAR_SECONDS;
use crate::lean_test_support::{
    DAY,
    NOW,
};

/// The Podman stand-in and rows of the cleanup's other tests.
use super::lean_podman_cleanup_tests::{
    Fake,
    image,
    spare_time,
    working_container,
};

/// The grace period of named images and volumes in these tests.
const GRACE: i64 = 7 * DAY;

/// An image row with no name,
/// built on `parent` (empty for none).
fn unnamed(
    id: &str,
    parent: &str,
    age: i64,
) -> Image {
    let mut row: Image = image(id, "<none>", "<none>", age);
    row.parent = String::from(parent);
    return row;
}

/// A pass over this Podman and the lines it printed.
fn a_pass(
    fake: &Fake,
    dry_run: bool,
) -> (PodmanOutcome, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        fake,
        &HashSet::new(),
        GRACE,
        NOW,
        dry_run,
        &spare_time(),
        &mut log,
    );
    return (outcome, log);
}

#[test]
fn an_unused_image_with_no_name_goes_once_it_is_older_than_the_bar_of_the_build_folders() {
    let fake: Fake = Fake::with_images(vec![
        unnamed("older", "", FOLDER_AGE_BAR_SECONDS + 1),
        unnamed("at-bar", "", FOLDER_AGE_BAR_SECONDS),
    ]);
    let (outcome, _) = a_pass(&fake, false);
    assert_eq!(outcome.images, vec![String::from("older")], "{outcome:?}");
}

#[test]
fn a_named_image_and_a_volume_of_two_days_keep_their_seven_days() {
    let mut fake: Fake = Fake::with_images(vec![
        image("aaa111", "localhost/gate", "s1", 2 * DAY),
        image("bbb222", "localhost/gate", "s2", DAY),
    ]);
    fake.volumes = vec![Volume {
        name: String::from("young-volume"),
        created: NOW - 2 * DAY,
    }];
    let (outcome, _) = a_pass(&fake, false);
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(outcome.volumes.is_empty(), "{outcome:?}");
}

#[test]
fn a_working_container_goes_after_the_same_day() {
    let mut fake: Fake = Fake::with_images(Vec::new());
    fake.containers = vec![
        working_container("older", "image-a", FOLDER_AGE_BAR_SECONDS + 1),
        working_container("at-bar", "image-b", FOLDER_AGE_BAR_SECONDS),
    ];
    let (outcome, _) = a_pass(&fake, false);
    assert_eq!(outcome.containers, vec![String::from("older")], "{outcome:?}");
}

#[test]
fn an_image_another_that_stays_is_built_on_is_not_asked_for_and_gets_no_line() {
    let fake: Fake = Fake::with_images(vec![
        unnamed("base", "", 5 * DAY),
        unnamed("middle", "base", 4 * DAY),
        image("aaa111", "localhost/gate", "s1", DAY),
        unnamed("under-young", "", 3 * DAY),
        unnamed("young", "under-young", 60),
    ]);
    let mut named: Vec<Image> = fake.images.clone();
    named[2].parent = String::from("middle");
    let fake: Fake = Fake::with_images(named);
    let (outcome, log) = a_pass(&fake, false);
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(fake.removal_calls.borrow().is_empty());
    assert!(log.is_empty(), "{log:?}");
    assert_eq!(outcome.kept_images.len(), 5, "{outcome:?}");
}

#[test]
fn a_chain_of_images_with_no_name_is_asked_for_from_its_newest_end() {
    // The listing order is not the order of the building.
    let fake: Fake = Fake::with_images(vec![
        unnamed("base", "", 5 * DAY),
        unnamed("leaf", "middle", 3 * DAY),
        unnamed("middle", "base", 4 * DAY),
    ]);
    let (outcome, _) = a_pass(&fake, false);
    assert_eq!(
        *fake.removal_calls.borrow(),
        vec![
            vec![String::from("leaf")],
            vec![String::from("middle")],
            vec![String::from("base")],
        ],
        "{outcome:?}"
    );
}

#[test]
fn no_image_goes_while_a_build_of_this_account_runs_or_cannot_be_ruled_out() {
    for builds in [Ok(true), Err(String::from("procfs is not there"))] {
        let mut fake: Fake = Fake::with_images(vec![unnamed("cached", "", 9 * DAY)]);
        fake.builds = builds;
        let (outcome, _) = a_pass(&fake, false);
        assert!(outcome.images.is_empty(), "{outcome:?}");
        assert!(fake.removal_calls.borrow().is_empty());
        assert_eq!(outcome.kept_images.len(), 1, "{outcome:?}");
    }
}
