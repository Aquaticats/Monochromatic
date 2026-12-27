//! The tests of what goes after a day:
//! an image that carries no name and a working container of a build that ended,
//! each weighed against the bar of the build folders;
//! and of what stays:
//! a named image within its seven days,
//! a volume within its seven days,
//! an image another one that stays is built on,
//! and every image while a build of this account runs.

use std::{
    collections::{
        HashMap,
        HashSet,
    },
    os::unix::fs::PermissionsExt,
};

use crate::lean::age_bars::BUILD_LEFTOVER_AGE_SECONDS;
use crate::lean::podman_cleanup::{
    Image,
    KeepCause,
    PodmanApi,
    PodmanOutcome,
    Volume,
    clean_podman,
    summary_lines,
};
use crate::lean::podman_real::RealPodman;
use crate::lean::test_support::scratch;
use crate::lean::test_support::{
    DAY,
    NOW,
};

/// The Podman stand-in and rows of the cleanup's other tests.
use super::podman_cleanup_tests::{
    Fake,
    image,
    spare_time,
    working_container,
    write_process,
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
        unnamed("older", "", BUILD_LEFTOVER_AGE_SECONDS + 1),
        unnamed("at-bar", "", BUILD_LEFTOVER_AGE_SECONDS),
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
        working_container("older", "image-a", BUILD_LEFTOVER_AGE_SECONDS + 1),
        working_container("at-bar", "image-b", BUILD_LEFTOVER_AGE_SECONDS),
    ];
    let (outcome, _) = a_pass(&fake, false);
    assert_eq!(
        outcome.containers,
        vec![String::from("older")],
        "{outcome:?}"
    );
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
    let mut relisted: Fake = Fake::with_images(named);
    relisted.room = drive(200);
    let (outcome, log) = a_pass(&relisted, false);
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(relisted.removal_calls.borrow().is_empty());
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

/// A stand-in `podman` with two old images that carry no name,
/// whose first removal makes a `podman build` appear in the process table it is given.
fn a_podman_beside_which_a_build_starts(
    root: &std::path::Path,
    proc_root: &std::path::Path,
) -> std::path::PathBuf {
    let program: std::path::PathBuf = root.join("podman");
    let account: u32 = rustix::process::geteuid().as_raw();
    let created: i64 = NOW - 3 * DAY;
    let images: String = format!(
        "[{{\"Id\":\"aaaaaaaaaaaa\",\"Created\":{created}}},{{\"Id\":\"bbbbbbbbbbbb\",\"Created\":{created}}}]"
    );
    write_process(proc_root, "10", account, &["/usr/bin/podman", "images"]);
    let started: std::path::PathBuf = root.join("a-build");
    write_process(&started, "11", account, &["/usr/bin/podman", "build", "."]);
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$*\" >> \"{calls}\"\n\
             case \"$1 $2\" in\n\
             'images '*) printf '%s\\n' '{images}' ;;\n\
             'ps '*|'volume '*) printf '%s\\n' '[]' ;;\n\
             'image exists') exit 0 ;;\n\
             'image inspect') if [ \"$4\" = '{{{{json .RepoTags}}}}' ]; then printf '[]\\n'; else printf 'sha256:%s\\n' \"$5\"; fi ;;\n\
             'rmi '*) cp -R '{started}/11' '{proc}/11' ;;\n\
             *) exit 99 ;;\n\
             esac\n",
            calls = root.join("calls.log").display(),
            started = started.display(),
            proc = proc_root.display()
        ),
    )
    .expect("write the stand-in podman");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
    return program;
}

#[test]
fn a_build_that_appears_in_the_process_table_during_the_pass_loses_no_further_image() {
    let root = scratch();
    let proc_root: std::path::PathBuf = root.path().join("proc");
    let program: std::path::PathBuf = a_podman_beside_which_a_build_starts(root.path(), &proc_root);
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &RealPodman::running_with_proc_root(&program, &proc_root),
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert_eq!(
        outcome.images,
        vec![String::from("aaaaaaaaaaaa")],
        "{log:?}"
    );
    let asked: String =
        std::fs::read_to_string(root.path().join("calls.log")).expect("the calls of the stand-in");
    let removals: Vec<&str> = asked
        .lines()
        .filter(|line| return line.starts_with("rmi "))
        .collect();
    assert_eq!(removals, vec!["rmi aaaaaaaaaaaa"], "{asked}");
    assert_eq!(
        outcome.kept_images[0].1,
        KeepCause::BuildRunning,
        "{outcome:?}"
    );
}

/// The names of an image and the room of Podman's drive are read from what the program says,
/// and a program that says nothing usable gives neither.
#[test]
fn the_names_of_an_image_and_the_room_of_podmans_drive_are_read_from_its_answers() {
    let root = scratch();
    let program: std::path::PathBuf = root.path().join("podman");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n\
             case \"$1\" in\n\
             info) printf '%s\\n' '{storage}' ;;\n\
             image) if [ \"$5\" = named ]; then printf '[\"localhost/gate:s1\"]\\n'; else printf 'null\\n'; fi ;;\n\
             esac\n",
            storage = root.path().display()
        ),
    )
    .expect("write the stand-in podman");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let podman: RealPodman = RealPodman::running(&program);
    assert_eq!(
        podman.names_of("named"),
        Ok(vec![String::from("localhost/gate:s1")])
    );
    assert_eq!(podman.names_of("bare"), Ok(Vec::new()));
    assert!(podman.storage_room().is_some());
    assert!(
        RealPodman::running(std::path::Path::new("/nonexistent/podman"))
            .storage_room()
            .is_none()
    );
}

/// A drive of 400 GiB,
/// whose free-room bound is a quarter of it,
/// with this many GiB free.
fn drive(free_gib: u64) -> Option<(u64, u64)> {
    let gib: u64 = 1 << 30;
    return Some((400 * gib, free_gib * gib));
}

/// An image with no name on `parent`,
/// whose listed size,
/// the parent's included,
/// is this many GiB.
fn sized(
    id: &str,
    parent: &str,
    age: i64,
    listed_gib: u64,
) -> Image {
    let mut row: Image = unnamed(id, parent, age);
    row.size = listed_gib << 30;
    return row;
}

#[test]
fn room_running_short_takes_the_images_within_the_day_oldest_first_until_there_is_room() {
    let images: Vec<Image> = vec![
        sized("newest", "", 100, 30),
        sized("oldest", "", 900, 30),
        sized("middle", "", 500, 30),
    ];
    let mut fake: Fake = Fake::with_images(images.clone());
    // 100 GiB is the bound: 50 free and two images of 30 GiB pass it, so the third stays.
    fake.room = drive(50);
    let (outcome, log) = a_pass(&fake, false);
    assert_eq!(
        outcome.images,
        vec![String::from("oldest"), String::from("middle")],
        "{log:?}"
    );
    assert_eq!(outcome.images_for_room, 2, "{outcome:?}");
    assert_eq!(outcome.kept_images.len(), 1, "{outcome:?}");
    assert_eq!(
        outcome.kept_images[0].1,
        KeepCause::WithinADay,
        "{outcome:?}"
    );
    // With room enough, and with room that cannot be read, none of them goes.
    for room in [drive(100), None] {
        let mut full: Fake = Fake::with_images(images.clone());
        full.room = room;
        let (kept, _) = a_pass(&full, false);
        assert!(kept.images.is_empty(), "{kept:?}");
        assert_eq!(kept.kept_images.len(), 3, "{kept:?}");
    }
    // A dry run frees nothing, so it names every one of them.
    let mut dry: Fake = Fake::with_images(images);
    dry.room = drive(50);
    let (would, _) = a_pass(&dry, true);
    assert_eq!(would.images.len(), 3, "{would:?}");
    assert!(dry.removal_calls.borrow().is_empty());
}

#[test]
fn room_counts_what_an_image_holds_of_its_own_and_takes_a_chain_from_its_newest_end() {
    let mut fake: Fake = Fake::with_images(vec![
        sized("old-base", "", 5 * DAY, 40),
        sized("young-mid", "old-base", 800, 45),
        sized("young-leaf", "young-mid", 700, 46),
        sized("other", "", 600, 30),
    ]);
    fake.room = drive(50);
    let (outcome, log) = a_pass(&fake, false);
    // The leaf holds 1 GiB of its own, the middle 5 and the base under it 40: 96 GiB, so one more has to go.
    assert_eq!(
        outcome.images,
        vec![
            String::from("young-leaf"),
            String::from("young-mid"),
            String::from("old-base"),
            String::from("other"),
        ],
        "{log:?}"
    );
}

#[test]
fn a_young_image_a_container_uses_stays_however_short_room_is() {
    let mut fake: Fake = Fake::with_images(vec![
        sized("base", "", 5 * DAY, 10),
        sized("held", "base", 100, 20),
    ]);
    fake.containers = vec![working_container("young-work", "held", 60)];
    fake.room = drive(1);
    let (outcome, _) = a_pass(&fake, false);
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(fake.removal_calls.borrow().is_empty());
}

#[test]
fn a_build_that_starts_while_the_pass_removes_stops_the_removals() {
    let mut fake: Fake = Fake::with_images(vec![
        unnamed("first", "", 3 * DAY),
        unnamed("second", "", 3 * DAY),
        unnamed("third", "", 100),
    ]);
    fake.room = drive(1);
    fake.build_starts_after = Some(1);
    let (outcome, log) = a_pass(&fake, false);
    assert_eq!(outcome.images, vec![String::from("first")], "{log:?}");
    assert_eq!(fake.removal_calls.borrow().len(), 1);
    assert!(
        outcome
            .kept_images
            .iter()
            .all(|(_, cause, _)| return *cause == KeepCause::BuildRunning),
        "{outcome:?}"
    );
    assert_eq!(outcome.kept_images.len(), 2, "{outcome:?}");
}

#[test]
fn an_image_given_a_name_after_the_listing_is_not_removed() {
    let mut fake: Fake = Fake::with_images(vec![unnamed("cached", "", 3 * DAY)]);
    fake.given_names = HashMap::from([(
        String::from("cached"),
        vec![String::from("localhost/gate:new")],
    )]);
    let (outcome, log) = a_pass(&fake, false);
    assert!(fake.removal_calls.borrow().is_empty(), "{log:?}");
    assert_eq!(
        outcome.kept_images[0].1,
        KeepCause::ChangedOrUnanswered,
        "{outcome:?}"
    );
}

#[test]
fn the_summary_says_how_many_of_each_kind_stay_for_which_reason() {
    let mut fake: Fake = Fake::with_images(vec![
        unnamed("base", "", 5 * DAY),
        unnamed("held", "base", 4 * DAY),
        unnamed("young", "", 100),
        image("aaa111", "localhost/gate", "s1", DAY),
    ]);
    fake.containers = vec![working_container("young-work", "held", 60)];
    fake.volumes = vec![Volume {
        name: String::from("young-volume"),
        created: NOW - DAY,
    }];
    let (outcome, _) = a_pass(&fake, false);
    let lines: Vec<String> = summary_lines(&outcome, false);
    for expected in [
        "  images kept by reason: 1 used by a container; 1 under an image that stays, which is built on them; 1 within the day; 1 within the grace period",
        "  working containers kept by reason: 1 within the day",
        "  volumes kept by reason: 1 within the grace period",
    ] {
        assert!(
            lines.iter().any(|line| return line == expected),
            "{expected}: {lines:#?}"
        );
    }
}
