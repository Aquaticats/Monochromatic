//! What:
//!  Controls for putting one planned worktree write in place:
//!  the entry the write judged,
//!  the private name the entry is taken to,
//!  and the write that can still arrive through a descriptor opened before the take.
//! Why:
//!  A judgement and a write are separate steps,
//!  so the bytes a person's program writes into the entry the take renamed are the thing every
//!  control here asks about:
//!  the path either holds them or names where they are,
//!  and the merge never reports a write that threw them away.

use super::{
    SetAsides,
    place_file_awaiting,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_place_judgement::JudgedFile;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_forms::FileWrite;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::file_identity;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::ASIDE_PREFIX;
/// What:
///  `wait_within` waits for a child this control started itself,
///  for no longer than the ceiling it is given,
///  and at that ceiling kills the child and answers an error naming what was left running.
/// Why:
///  A control that waited on a child with no ceiling held the whole suite when the child never ended
///  (issue 6436),
///  and the ceiling this helper is given is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = waitWithin(child, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// The bytes the branch holds at the path the merge carries.
const BEFORE: &str = "the line the branch had\n";

/// The bytes the merge carries to the path.
const MERGED: &str = "the line the merge brings\n";

/// The bytes a program that kept its descriptor writes into the entry the take renamed.
const THE_EDIT: &str = "an edit written through a descriptor that was opened before the take\n";

/// The identifier the merge these controls act for names itself by,
/// which every private name a take makes here carries.
const A_MERGES_ID: &str = "20202020-0000-4000-8000-000000000020";

/// The file's mode.
const MODE: &str = "100644";

/// What:
///  How long a control waits for a child of its own that it has just signalled.
/// Why:
///  A child that has been signalled ends at once on this machine,
///  and the crate's own window for reaping a `SIGKILL`ed child is five seconds
///  (`REAPING`,
///  `the_real_git_and_the_stand_ins_a_control_starts/fixture_git_query_bounds.rs`),
///  so this ceiling is six of those windows and only stops a hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CEILING_OF_A_CONTROLS_WAIT = seconds(30);
/// ```
const THE_CEILING_OF_A_CONTROLS_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// The private names a take of `location` left in its directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asidesBeside = (location) => readdirSync(dirname(location)).filter((name) => name.startsWith(ASIDE_PREFIX));
/// ```
fn asides_beside(location: &Path) -> Vec<PathBuf> {
    let Some(directory) = location.parent() else {
        return Vec::new();
    };
    let Ok(listing) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(ASIDE_PREFIX) {
            found.push(entry.path());
        }
    }
    found.sort();
    return found;
}

/// What:
///  A file a process holds open is never dropped with the private name of a carry's take,
///  and the bytes a write through that descriptor puts there are still readable afterwards.
/// Why:
///  `take_judged_awaiting` renames the worktree file to a private name and checks its bytes there,
///  and a process that opened the file before that rename keeps a descriptor to the same inode.
///  Removing the private name after the merge's own entry is placed leaves those newly written
///  bytes on an inode with no name at all,
/// which is how a merge succeeds and loses a save
///  (a Kimi K3.1 Pro audit of every wait since `0.6.1-alpha.8`,
/// its first finding).
///  The proof the second pass already uses is the same one:
/// the identity the take checked is unchanged,
/// no process this command can read holds the file open,
/// and its bytes are still the ones the merge's capture holds (`merge_isolation_take_asides.rs`,
/// `may_remove_the_aside_awaiting`).
///  The holder is a child of this process,
///  because the scan for open descriptors leaves this process out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holderOf(location); const placed = await placeFile({ judged, bytes: MERGED }); expect(asidesBesides(location)).toHaveLength(1); write(held, THE_EDIT); expect(read(asidesBesides(location)[0])).toEqual(THE_EDIT);
/// ```
#[test]
fn a_file_a_process_holds_open_is_kept_when_a_carry_replaces_it() {
    let root: PathBuf = fixture("carry-place-held-open");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("f.txt"), BEFORE).expect("the branch's file");
    git(repo.as_path(), &["add", "--", "f.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let location: PathBuf = repo.join("f.txt");
    let object: String = git_text(repo.as_path(), &["hash-object", "--", "f.txt"])
        .trim()
        .to_owned();
    let judged: JudgedFile = JudgedFile {
        identity: file_identity(location.as_path()),
        content: Some(object),
    };
    // The descriptor the writer keeps is this process's, so the write it makes can be asked about after the placement; the
    //  child holds the same inode open, which is what the scan for holders can see.
    let mut writer: std::fs::File = std::fs::File::options()
        .write(true)
        .open(location.as_path())
        .expect("the writer's descriptor");
    let held_open: std::fs::File =
        std::fs::File::open(location.as_path()).expect("the descriptor to hand on");
    let mut holder: std::process::Command = std::process::Command::new("sleep");
    holder
        .arg("120")
        .stdin(std::process::Stdio::from(held_open));
    // The holder dies with this test thread, so a control that fails leaves no program behind holding the file.
    let mut holding: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut holder)
            .expect("a program holding the file open");
    drop(holder);
    let mut held: Vec<PathBuf> = Vec::new();
    let mut unproven: Vec<PathBuf> = Vec::new();
    let placed = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
        let mut set_asides: SetAsides<'_> = SetAsides {
            held_open: &mut held,
            unproven: &mut unproven,
            keep_the_planned_bytes: false,
        };
        return place_file_awaiting(
            &git_context(),
            repo.as_path(),
            b"f.txt",
            &judged,
            &FileWrite::Bytes {
                bytes: MERGED.as_bytes().to_vec(),
                mode: String::from(MODE),
                the_persons_bits: None,
            },
            A_MERGES_ID,
            &mut set_asides,
        )
        .await;
    })
    .expect("the runtime runs the placement")
    .expect("the placement goes through");
    let kept: Vec<PathBuf> = asides_beside(location.as_path());
    // The descriptor the writer kept writes now, into the inode the take renamed.
    writer
        .write_all(THE_EDIT.as_bytes())
        .expect("the write through the descriptor the writer kept");
    writer.flush().expect("the write reaches the file");
    let said: String = format!("{placed:?} {held:?}");
    assert_eq!(
        kept.len(),
        1,
        "the entry a process holds open is kept under its private name, not removed: {kept:?} ({said})"
    );
    assert_eq!(
        held, kept,
        "the placement hands the private name it kept to its caller, which says it: {said}"
    );
    assert_eq!(
        std::fs::read(kept[0].as_path()).expect("the kept entry"),
        THE_EDIT.as_bytes(),
        "the bytes written through the descriptor are still readable"
    );
    assert_eq!(
        std::fs::read(location.as_path()).expect("the merge's entry"),
        MERGED.as_bytes(),
        "the merge's entry is at the path"
    );
    // What: the killed holder is reaped under this control's own ceiling, so a child the kernel delays cannot hold the run.
    holding.kill().expect("the holder ends");
    wait_within(holding, THE_CEILING_OF_A_CONTROLS_WAIT).expect("reaped");
    remove(root.as_path());
}

/// What:
///  A file a carry deletes is removed from the path,
///  and the entry it held is kept and nameable when a process can still write into it.
/// Why:
///  The removal path removes the private name of the entry it took aside,
///  and that entry is the only name a write through a descriptor opened before the take can reach
///  (a Kimi K3.1 Pro audit of every wait since `0.6.1-alpha.8`,
/// its first finding,
/// which named the removal at line 353 as well as the placing).
///  What the path loses is the merge's decision,
///  never the bytes a program wrote into the entry beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holderOf(location); const placed = await placeFile({ judged, write: { kind: 'remove' } }); expect(exists(location)).toBe(false); expect(asidesBesides(location)).toHaveLength(1); write(held, AN_EDIT); expect(read(asidesBesides(location)[0])).toEqual(AN_EDIT);
/// ```
#[test]
fn a_file_a_process_holds_open_is_kept_when_a_carry_deletes_it() {
    let root: PathBuf = fixture("carry-place-held-open-delete");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("f.txt"), BEFORE).expect("the branch's file");
    git(repo.as_path(), &["add", "--", "f.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let location: PathBuf = repo.join("f.txt");
    let object: String = git_text(repo.as_path(), &["hash-object", "--", "f.txt"])
        .trim()
        .to_owned();
    let judged: JudgedFile = JudgedFile {
        identity: file_identity(location.as_path()),
        content: Some(object),
    };
    let mut writer: std::fs::File = std::fs::File::options()
        .write(true)
        .open(location.as_path())
        .expect("the writer's descriptor");
    let held_open: std::fs::File =
        std::fs::File::open(location.as_path()).expect("the descriptor to hand on");
    let mut holder: std::process::Command = std::process::Command::new("sleep");
    holder
        .arg("120")
        .stdin(std::process::Stdio::from(held_open));
    // The holder dies with this test thread, so a control that fails leaves no program behind holding the file.
    let mut holding: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut holder)
            .expect("a program holding the file open");
    drop(holder);
    let mut held: Vec<PathBuf> = Vec::new();
    let mut unproven: Vec<PathBuf> = Vec::new();
    let placed = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
        let mut set_asides: SetAsides<'_> = SetAsides {
            held_open: &mut held,
            unproven: &mut unproven,
            keep_the_planned_bytes: false,
        };
        return place_file_awaiting(
            &git_context(),
            repo.as_path(),
            b"f.txt",
            &judged,
            &FileWrite::Remove,
            A_MERGES_ID,
            &mut set_asides,
        )
        .await;
    })
    .expect("the runtime runs the removal")
    .expect("the removal goes through");
    let said: String = format!("{placed:?} {held:?}");
    assert!(
        std::fs::symlink_metadata(location.as_path()).is_err(),
        "the path the merge deletes is free"
    );
    let kept: Vec<PathBuf> = asides_beside(location.as_path());
    writer
        .write_all(THE_EDIT.as_bytes())
        .expect("the write through the descriptor the writer kept");
    writer.flush().expect("the write reaches the file");
    assert_eq!(
        kept.len(),
        1,
        "the entry the removal took aside is kept when a program holds it open: {kept:?} ({said})"
    );
    assert_eq!(
        held, kept,
        "the removal hands the private name it kept to its caller, which says it: {said}"
    );
    assert_eq!(
        std::fs::read(kept[0].as_path()).expect("the kept entry"),
        THE_EDIT.as_bytes(),
        "the bytes written through the descriptor are still readable"
    );
    holding.kill().expect("the holder ends");
    wait_within(holding, THE_CEILING_OF_A_CONTROLS_WAIT).expect("reaped");
    remove(root.as_path());
}
