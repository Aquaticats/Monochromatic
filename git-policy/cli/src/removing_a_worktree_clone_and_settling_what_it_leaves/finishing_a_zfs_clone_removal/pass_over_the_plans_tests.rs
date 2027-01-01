//! What:
//!  The finish pass's controls over the plan folder itself:
//!  one look while no folder stands,
//!  a plan of every head word other than `gone` left untouched,
//!  a plan that does not read reported and left,
//!  a foreign entry never read,
//!  an empty folder removed with nothing printed,
//!  and a folder that is not a folder named once.
//! Why:
//!  These are the design's folder controls,
//!  and each one is red without the guard it proves
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The finish pass and the folder").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(thePass(fixture, liveFolder, gate, probe, settle)).toEqual([]);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::wrapper_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_fixtures::{
    AFolder,
    AGate,
    AOwedDestroyer,
    AProbe,
    ASettle,
    a_plan_for,
    stands,
    the_home,
    the_pass,
    the_pass_with_owed,
    the_plan_folder,
    write_the_plan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::OwedDestruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::line_of_a_destruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ScriptedHolders,
    a_clear_scan,
    a_scan_with_a_holder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_folder::{
    FolderLook,
    TheLivePlansFolder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE_GUID,
    RemovalFixture,
};
use std::path::PathBuf;

/// Every head word a pass must leave alone.
const OTHER_HEADS: &[HeadWord] = &[
    HeadWord::Present,
    HeadWord::Requested,
    HeadWord::Refused,
    HeadWord::Unknown,
];

#[test]
fn a_repository_with_no_plan_folder_is_looked_at_once_and_says_nothing() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-no-folder");
    let folder: AFolder = AFolder::answering(FolderLook::NoFolder);
    let settle: ASettle = ASettle::succeeding();
    let lines: Vec<String> = the_pass(
        &fixture,
        &folder,
        &AGate::passing(),
        &AProbe::absent(),
        &settle,
    );
    assert!(
        lines.is_empty(),
        "a repository with no plan folder prints nothing, and this one printed {lines:?}"
    );
    assert_eq!(
        folder.looks.get(),
        1,
        "the pass takes one look at the folder and no more"
    );
    assert!(
        !stands(the_plan_folder(&fixture).as_path()),
        "the pass never creates the plan folder"
    );
    assert_eq!(settle.calls.get(), 0, "nothing is settled without a plan");
}

#[test]
fn a_plan_whose_head_is_not_gone_is_left_without_a_word() {
    for &head in OTHER_HEADS {
        let name: String = format!("finish-pass-head-{}", head.word());
        let fixture: RemovalFixture = RemovalFixture::healthy(name.as_str());
        let plan = a_plan_for(&fixture, head);
        let path: PathBuf = write_the_plan(&fixture, &plan);
        let settle: ASettle = ASettle::succeeding();
        let lines: Vec<String> = the_pass(
            &fixture,
            &TheLivePlansFolder,
            &AGate::passing(),
            &AProbe::standing(),
            &settle,
        );
        assert!(
            lines.is_empty(),
            "a plan whose head is `{}` is left without a word, and this run printed {lines:?}",
            head.word()
        );
        assert!(stands(path.as_path()), "the plan stands after the pass");
        assert!(
            stands(
                the_home(&fixture)
                    .as_path()
                    .join("fix-flaky-test.binding")
                    .as_path()
            ),
            "its binding stands"
        );
        assert_eq!(
            settle.calls.get(),
            0,
            "no registration is settled for a plan the pass does not take"
        );
    }
}

#[test]
fn a_plan_that_does_not_read_is_named_and_left_where_it_stands() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-unreadable");
    let plan = a_plan_for(&fixture, HeadWord::Gone);
    let path: PathBuf = write_the_plan(&fixture, &plan);
    std::fs::write(path.as_path(), b"this is not a destruction plan\n")
        .expect("the plan's name holds other bytes");
    let settle: ASettle = ASettle::succeeding();
    let lines: Vec<String> = the_pass(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &settle,
    );
    assert_eq!(lines.len(), 1, "one line for one record that does not read");
    assert!(
        lines[0].contains(path.to_str().expect("the fixture's path is text")),
        "the line names the record: {}",
        lines[0]
    );
    assert!(
        stands(path.as_path()),
        "a record that does not read is never moved or removed"
    );
    assert_eq!(
        settle.calls.get(),
        0,
        "nothing is settled on a record that does not read"
    );
}

#[test]
fn a_foreign_entry_is_named_and_read_by_nobody() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-foreign");
    let folder: PlanFolder =
        PlanFolder::open_or_create(fixture.common()).expect("the plan folder opens");
    let foreign: PathBuf = folder.path().join("notes.txt");
    std::fs::write(foreign.as_path(), b"a person's note\n").expect("the foreign entry");
    let lines: Vec<String> = the_pass(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
    );
    assert_eq!(lines.len(), 1, "one line for one foreign entry");
    assert!(
        lines[0].contains("notes.txt"),
        "the line names the entry: {}",
        lines[0]
    );
    assert!(
        lines[0].contains("carries no clone GUID's name"),
        "the entry is refused by its name, never read as a plan: {}",
        lines[0]
    );
    assert!(stands(foreign.as_path()), "a foreign entry is left alone");
    assert!(
        stands(folder.path()),
        "the folder still holds an entry, so it stays"
    );
}

#[test]
fn an_empty_plan_folder_goes_with_nothing_printed() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-empty-folder");
    let folder: PlanFolder =
        PlanFolder::open_or_create(fixture.common()).expect("the plan folder opens");
    let lines: Vec<String> = the_pass(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
    );
    assert!(
        lines.is_empty(),
        "an empty folder is removed with nothing printed, and this run printed {lines:?}"
    );
    assert!(!stands(folder.path()), "the empty folder went");
}

#[test]
fn a_plan_folder_that_is_a_file_is_named_once_and_nothing_else_happens() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-folder-is-a-file");
    std::fs::create_dir_all(wrapper_folder(fixture.common()).as_path())
        .expect("the wrapper folder");
    let not_a_folder: PathBuf = the_plan_folder(&fixture);
    std::fs::write(not_a_folder.as_path(), b"not a folder\n").expect("a file at the folder's path");
    let settle: ASettle = ASettle::succeeding();
    let lines: Vec<String> = the_pass(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &settle,
    );
    assert_eq!(lines.len(), 1, "one line for the path that is no folder");
    assert!(
        lines[0].contains(not_a_folder.to_str().expect("the fixture's path is text")),
        "the line names the path: {}",
        lines[0]
    );
    assert!(
        stands(not_a_folder.as_path()),
        "the pass removes nothing at a path that is no folder"
    );
    assert_eq!(
        settle.calls.get(),
        0,
        "no plan was read, so nothing is settled"
    );
}

#[test]
fn the_plan_is_filed_under_its_clone_guid_and_no_other_name() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-filed-name");
    let plan = a_plan_for(&fixture, HeadWord::Gone);
    let path: PathBuf = write_the_plan(&fixture, &plan);
    assert_eq!(
        path.file_name()
            .map(|name| return name.to_string_lossy().into_owned()),
        Some(CLONE_GUID.to_string()),
        "the plan is filed under its clone's GUID"
    );
}

/// What:
///  An owed plan waits while a holder remains,
///  is destroyed when clear,
///  and a busy pool leaves it as it is.
/// Why:
///  The finish pass is the later command that takes an owed record up,
///  and it must not ask the pool while a copy of the mount stands.
#[test]
fn an_owed_plan_waits_for_its_holder_and_is_destroyed_once_clear() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-owed");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let path: PathBuf = write_the_plan(&fixture, &plan);
    let held: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    let busy: AOwedDestroyer = AOwedDestroyer {
        outcome: OwedDestruction::StillBusy,
        calls: std::cell::Cell::new(0),
    };
    let held_lines: Vec<String> = the_pass_with_owed(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
        &held,
        &busy,
    );
    assert!(
        held_lines.is_empty(),
        "a holder leaves the owed plan silently: {held_lines:?}"
    );
    assert_eq!(
        busy.calls.get(),
        0,
        "the destroyer is not asked while a holder stands"
    );
    assert!(stands(path.as_path()), "the owed plan stands");

    let clear: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let clear_lines: Vec<String> = the_pass_with_owed(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
        &clear,
        &busy,
    );
    assert_eq!(
        busy.calls.get(),
        1,
        "the clear holder state asks the destroyer once"
    );
    assert!(
        clear_lines.is_empty(),
        "a still-busy pool leaves the plan as it is: {clear_lines:?}"
    );
    assert!(
        stands(path.as_path()),
        "the busy pool leaves the owed plan standing"
    );

    let destroyed: AOwedDestroyer = AOwedDestroyer {
        outcome: OwedDestruction::Destroyed {
            origin: OriginCleanupDone::NoRecord {
                said: String::from("no origin cleanup was owed"),
            },
        },
        calls: std::cell::Cell::new(0),
    };
    let destroyed_lines: Vec<String> = the_pass_with_owed(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
        &clear,
        &destroyed,
    );
    assert_eq!(
        destroyed.calls.get(),
        1,
        "the destroyed state asks the destroyer once"
    );
    assert!(
        !stands(path.as_path()),
        "the owed plan goes once the clone is destroyed"
    );
    assert!(
        !destroyed_lines.is_empty(),
        "the pass prints that the owed plan finished"
    );
}

/// A deferred cleanup whose record update failed prints its outcome and failure lines.
#[test]
fn an_owed_plan_whose_origin_record_failure_is_reported_keeps_the_failure_lines() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-owed-record-failure");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let path: PathBuf = write_the_plan(&fixture, &plan);
    let clear: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let snapshot: String = fixture.origin_snapshot.clone();
    let destruction: String = line_of_a_destruction(snapshot.as_str());
    let record_path: PathBuf = fixture
        .common()
        .join("monochromatic-git-policy-cli")
        .join("origin-cleanups")
        .join("git-worktree-clone-origin-445566778899aabbccddeeff00112233");
    let refusal: String = String::from("not-this-accounts on `file`: mode 0664");
    let destroyed: AOwedDestroyer = AOwedDestroyer {
        outcome: OwedDestruction::Destroyed {
            origin: OriginCleanupDone::Finished {
                snapshot: Some(snapshot),
                line: Some(destruction.clone()),
                record_failure: Some(Box::new((record_path.clone(), refusal.clone()))),
            },
        },
        calls: std::cell::Cell::new(0),
    };
    let lines: Vec<String> = the_pass_with_owed(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
        &clear,
        &destroyed,
    );
    assert!(
        lines.iter().any(|line| return line == &destruction),
        "the finish pass prints the destruction line: {lines:?}"
    );
    assert!(
        lines.iter().any(|line| {
            return line.contains("could not be removed")
                && line.contains(record_path.display().to_string().as_str())
                && line.contains(refusal.as_str());
        }),
        "the finish pass prints the record failure: {lines:?}"
    );
    assert!(
        !lines
            .join("\n")
            .to_ascii_lowercase()
            .contains("nothing was destroyed"),
        "the finish pass never says nothing was destroyed: {lines:?}"
    );
    assert!(
        !stands(path.as_path()),
        "the owed plan is removed after the attempt"
    );
}

#[test]
fn an_owed_plan_a_process_cannot_see_is_left_without_a_line() {
    let fixture: RemovalFixture = RemovalFixture::healthy("finish-pass-owed-unseen");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let path: PathBuf = write_the_plan(&fixture, &plan);
    let clear: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let unseen: AOwedDestroyer = AOwedDestroyer {
        outcome: OwedDestruction::CloneNotVisible,
        calls: std::cell::Cell::new(0),
    };
    let lines: Vec<String> = the_pass_with_owed(
        &fixture,
        &TheLivePlansFolder,
        &AGate::passing(),
        &AProbe::absent(),
        &ASettle::succeeding(),
        &clear,
        &unseen,
    );
    assert_eq!(unseen.calls.get(), 1, "the owed destroyer is asked once");
    assert!(
        lines.is_empty(),
        "a process that cannot see the owed clone prints nothing: {lines:?}"
    );
    assert!(
        stands(path.as_path()),
        "the owed plan stands for the commit service"
    );
}
