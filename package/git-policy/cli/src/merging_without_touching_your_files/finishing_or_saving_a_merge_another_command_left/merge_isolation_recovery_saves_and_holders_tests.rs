//! What:
//!  Whether a save beside a path is the merge's own bytes:
//!  a save that arrives after a kill,
//!  one whose reading was cut short,
//!  one whose reading is gone,
//!  a take that recorded nothing,
//!  a merge that still runs and names the copy,
//!  a program still holding it open,
//!  a mode the path does not have,
//!  and a pipe beside the path.
//! Why:
//!  A save the command cannot prove is its own may be the person's,
//!  so no copy is deleted and no command waits on a pipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(read(copy)).toEqual(theBytesOfACommit(world, oid, path)); expect(exists(copy)).toBe(true);
//! ```

use super::fixtures::{
    World,
    an_earlier_releases_name,
    half_carried,
    place,
    record_of,
    world,
};
use super::readings::the_bytes_of_a_commit;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction;
/// What:
///  `output_of_within_bound` runs a command this control built and answers its output,
///  waiting on this thread for no longer than the ceiling it is given;
///  at that ceiling it ends the child and answers an error saying how long it waited.
/// Why:
///  A control that ran `mkfifo` with no ceiling held the whole suite when that program never answered
///  (issue 6436),
///  and the ceiling it is given here is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    TransactionOwner,
    current_transaction_owner,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How long one command of this control may run before the wait ends it.
/// Why:
///  The crate gives one command of a control sixty seconds
///  (`FIXTURE_GIT_BOUND`,
///  `the_real_git_and_the_stand_ins_a_control_starts/fixture_git_query_bounds.rs`),
///  sized from the longest disk stall one `fsync` of a trivial command showed on this host,
///  4.74 s;
///  `mkfifo` writes one directory entry and answers in milliseconds,
///  and a program that has not answered in this long is a child the control would otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMAND_OF_THIS_CONTROL_IS_GIVEN = FIXTURE_GIT_BOUND; // 60 s
/// ```
const A_COMMAND_OF_THIS_CONTROL_IS_GIVEN: std::time::Duration = FIXTURE_GIT_BOUND;

use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges;
/// What:
///  A save that holds exactly the merge's bytes and arrives after a kill stands,
///  because the reading of what Git's update left travels beside the record.
/// Why:
///  The recovery of a killed merge had no reading of its own,
/// so a person's save whose bytes accept every line the
///  merge brought was read as the merge's own file and replaced with their older layer,
/// and the bytes of their newer
///  decision existed nowhere (`merge-carry-review-round-2-findings-1`,
/// its third finding).
/// The reading the command that moved the checkout made is
///  what tells the two apart,
/// so a recovery reads it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world); writeLandedRecord(gitDir, id, landedOf(root, ['f.txt'])); write('f.txt', mergeVersion); await recover(...); expect(read('f.txt')).toEqual(mergeVersion); expect(sink).toContain('changed');
/// ```
#[test]
fn a_save_of_the_merges_own_bytes_after_a_kill_stands() {
    let world: World = world("merge-recovery-landed-reading");
    let id: &str = "26262626-0000-4000-8000-000000000026";
    let _capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture = half_carried(&world, id);
    let merged: Vec<u8> = the_bytes_of_a_commit(&world, world.new_oid.as_str(), "f.txt");
    // What the command that moved the checkout read, written where the recovery of a kill finds it.
    let landed: Vec<crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::LandedFile> =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::landed_of(
            world.repo.as_path(),
            &[b"f.txt".to_vec()],
        );
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::write_landed_record(
        world.git_dir.as_path(),
        id,
        landed.as_slice(),
    );
    // The person's editor saves its buffer, which holds the merge's version and no longer their older line.
    std::fs::write(world.repo.join("f.txt"), merged.as_slice()).expect("the save");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::AlreadyLanded,
        "the merge is the branch's"
    );
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        merged,
        "the newer save stands"
    );
    assert!(
        text.contains("f.txt"),
        "the line names the path it left alone: {text}"
    );
    assert!(
        text.contains("changed"),
        "the line says the path changed after the capture: {text}"
    );
    assert!(
        !text.contains("git merge refs/heads/"),
        "the line never calls a repository ref the merge the person ran: {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  A save of the merge's own bytes stands when the reading of what Git's update left was cut short,
///  and the bytes this merge carries for the path are kept beside it and named.
/// Why:
///  The reading is written under a private name and renamed onto its own,
/// so a kill cannot leave half of it;
///  a reading that is
///  present and cannot be read is still a state this command must not answer by writing over the file:
/// a save made
///  after the kill holds exactly the merge's own bytes,
/// and the byte comparison cannot tell it from Git's own write,
///  so the file is left as it is and the layer the carry would have written is kept at a copy the person is told about
/// (`SPEC.md`,
/// the copy whose bytes the file at its path holds again;
/// a Kimi K3.1 Pro review of `bc3d54f9cd`,
/// its fourth finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world); writeLandedRecord(id, landedOf(['f.txt'])); truncate(landedOf(id), half); write('f.txt', mergeVersion); await recover(...); expect(read('f.txt')).toEqual(mergeVersion); const aside = asidesOf('f.txt')[0]; expect(read(aside)).toEqual(`${mergeVersion}${PERSON_LINE}\n`);
/// ```
#[test]
fn a_save_of_the_merges_own_bytes_stands_when_the_reading_was_cut_short() {
    let world: World = world("merge-recovery-torn-landed-reading");
    let id: &str = "27272727-0000-4000-8000-000000000027";
    let _capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture = half_carried(&world, id);
    let merged: Vec<u8> = the_bytes_of_a_commit(&world, world.new_oid.as_str(), "f.txt");
    let landed: Vec<crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::LandedFile> =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::landed_of(
            world.repo.as_path(),
            &[b"f.txt".to_vec()],
        );
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::write_landed_record(
        world.git_dir.as_path(),
        id,
        landed.as_slice(),
    );
    // The bytes a killed write left before the record took its own name: half of a complete record.
    let record: PathBuf =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::landed_record_path(world.git_dir.as_path(), id);
    let whole: Vec<u8> = std::fs::read(record.as_path()).expect("the reading");
    std::fs::write(record.as_path(), &whole[..whole.len() / 2]).expect("the cut reading");
    std::fs::write(world.repo.join("f.txt"), merged.as_slice()).expect("the save");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::AlreadyLanded,
        "the merge is the branch's"
    );
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    let saved: Vec<u8> = std::fs::read(world.repo.join("f.txt")).expect("f.txt");
    assert_eq!(
        saved, merged,
        "the save stands: nothing proved it was the entry Git's update wrote"
    );
    let kept: Vec<crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::Aside> =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::asides_of(
            world.repo.join("f.txt").as_path(),
        );
    assert_eq!(
        kept.len(),
        1,
        "the bytes this merge carried are kept beside the path"
    );
    let carried: String =
        String::from_utf8(std::fs::read(kept[0].path.as_path()).expect("the kept layer"))
            .expect("the kept layer is text");
    assert_eq!(
        carried, "f.txt feature\nthe person's line\n",
        "the layer the carry would have written is whole"
    );
    assert!(
        text.contains(kept[0].path.to_string_lossy().as_ref()),
        "the copy is named: {text}"
    );
    assert!(
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::record_of_a_control(
            world.git_dir.as_path(),
            kept[0].path.as_path()
        )
        .exists(),
        "the copy is recorded, so a later command decides it again"
    );
    remove(world.parent.as_path());
}

/// What:
///  The same,
/// for a record whose reading was removed before the record it belongs to.
/// Why:
///  A cleanup that deleted the reading first left a record with no reading,
/// and the next command then read the checkout
///  by bytes alone and wrote the older layer over a save made after the crash;
/// the removal now takes the record first,
/// so a kill
///  leaves a reading no command reads instead,
/// and the recovery keeps both whatever the state it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world); rm(landedOf(id)); write('f.txt', mergeVersion); await recover(...); expect(read('f.txt')).toEqual(mergeVersion); expect(asidesOf('f.txt')).toHaveLength(1);
/// ```
#[test]
fn a_save_of_the_merges_own_bytes_stands_when_the_reading_is_gone() {
    let world: World = world("merge-recovery-no-landed-reading");
    let id: &str = "27272727-0000-4000-8000-0000000000a7";
    let _capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture = half_carried(&world, id);
    let merged: Vec<u8> = the_bytes_of_a_commit(&world, world.new_oid.as_str(), "f.txt");
    std::fs::write(world.repo.join("f.txt"), merged.as_slice()).expect("the save");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::AlreadyLanded,
        "the merge is the branch's"
    );
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        merged,
        "the save stands"
    );
    let kept: Vec<crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::Aside> =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::asides_of(
            world.repo.join("f.txt").as_path(),
        );
    assert_eq!(
        kept.len(),
        1,
        "the bytes this merge carried are kept beside the path"
    );
    assert_eq!(
        std::fs::read(kept[0].path.as_path()).expect("the kept layer"),
        b"f.txt feature\nthe person's line\n",
        "the layer the carry would have written is whole"
    );
    assert!(
        text.contains(kept[0].path.to_string_lossy().as_ref()),
        "the copy is named: {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  A take a killed placement left with no record of itself is put back before a landed merge is finished,
///  so the person's file is not left absent while its bytes wait beside the path.
/// Why:
///  The take registers a kept copy only after the placement returns,
/// so a kill between the rename and the placement leaves a
///  private name no record names;
/// the recovery of a merge the branch already names carried the capture without putting
///  that name back,
/// read the empty path as somebody else's write,
/// and dropped the record and the capture ref with the person's
///  file still absent (a Kimi K3.1 Pro review of `bc3d54f9cd`,
/// its first finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world); writeLandedRecord(id); rename('f.txt', asideName('f.txt', id)); await recover(...); expect(read('f.txt')).toEqual("f.txt feature\nthe person's line\n"); expect(exists(aside)).toBe(false); expect(exists(record)).toBe(false);
/// ```
#[test]
fn a_take_that_recorded_nothing_is_put_back_before_a_landed_merge_finishes() {
    let world: World = world("merge-recovery-unrecorded-take");
    let id: &str = "28282828-0000-4000-8000-000000000082";
    let _capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture = half_carried(&world, id);
    let record: PathBuf =
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_path(world.git_dir.as_path(), id);
    let landed: Vec<crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::LandedFile> =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::landed_of(
            world.repo.as_path(),
            &[b"f.txt".to_vec()],
        );
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::write_landed_record(
        world.git_dir.as_path(),
        id,
        landed.as_slice(),
    );
    let location: PathBuf = world.repo.join("f.txt");
    let aside: PathBuf =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::aside_name(location.as_path(), id);
    std::fs::rename(location.as_path(), aside.as_path())
        .expect("the take the killed placement left");
    // The bytes the placement had written under its own private name, which no record names and the next command makes again.
    let private: PathBuf = world
        .repo
        .join(format!(".cli-git-carry-{}-0-1-f.txt", std::process::id()));
    std::fs::write(private.as_path(), b"f.txt feature\nthe person's line\n")
        .expect("the placement's own bytes");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::AlreadyLanded,
        "the merge is the branch's"
    );
    assert_eq!(
        std::fs::read(location.as_path()).expect("the person's file is back"),
        b"f.txt feature\nthe person's line\n",
        "the file is back with the merge and the person's own line: {text}"
    );
    assert!(
        !aside.exists(),
        "the entry that was put back is not left beside the path: {text}"
    );
    assert!(
        !record.exists(),
        "the record goes once every byte of the person's is in the file"
    );
    remove(world.parent.as_path());
}

/// What:
///  A copy a merge that still runs names is left alone by a command beside it.
/// Why:
///  A live merge keeps a copy because a path it is still writing was in the way,
/// and a command that put the copy
///  back under that merge made Git refuse the checkout it was about to make,
/// so a command with nothing to do with the
///  merge turned a safe merge into a failed one
/// (a Kimi K3.1 Pro review of `bc3d54f9cd`,
/// its second finding;
/// `SPEC.md`,
/// the record of a merge whose owner still runs).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOf(liveOwner); aside = asideName('f.txt', id); keepCopy(aside); rm('f.txt'); await recover(...); expect(exists('f.txt')).toBe(false); expect(exists(aside)).toBe(true);
/// ```
#[test]
fn a_copy_a_merge_that_still_runs_names_is_left_alone() {
    let world: World = world("merge-recovery-live-merge-copy");
    let id: &str = "29292929-0000-4000-8000-000000000092";
    let owner: TransactionOwner = current_transaction_owner(id, "2026-10-29T00:00:00.000Z")
        .expect("the owner of this control");
    let record: PathBuf = record_of(&world, owner, Some("refs/heads/main"));
    let location: PathBuf = world.repo.join("f.txt");
    let aside: PathBuf =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::aside_name(location.as_path(), id);
    std::fs::write(aside.as_path(), b"the person's untracked bytes\n")
        .expect("the copy the live merge kept");
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::keep_the_copy(
        world.git_dir.as_path(),
        location.as_path(),
        aside.as_path(),
    );
    std::fs::remove_file(location.as_path()).expect("the path the live merge cleared");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::OwnerActive,
        "the record of a merge that still runs is not settled"
    );
    assert!(
        std::fs::symlink_metadata(location.as_path()).is_err(),
        "the path the live merge cleared stays free: {text}"
    );
    assert!(
        aside.exists(),
        "the copy the live merge kept is not put back under it: {text}"
    );
    assert!(
        !text.contains("put back"),
        "the command says nothing about putting a copy back: {text}"
    );
    assert!(
        record.exists(),
        "the record of the merge that still runs stays"
    );
    remove(world.parent.as_path());
}

/// What:
///  A copy a program still has open is not removed when the file at its path holds the same bytes.
/// Why:
///  A write through a descriptor opened before the take lands in the inode the copy names,
/// and an unlink of that name
///  while the writer lives leaves the write with no path at all,
/// so the copy goes only on the proof the aside's own end
///  asks for:
/// no process this command can read holds it open
/// (a Kimi K3.1 Pro review of `bc3d54f9cd`,
/// its third finding).
///  The body runs in a child of this test binary that holds this one test,
///  because a descriptor this process opens is a fact the whole process shares:
/// a fork of another thread of a threaded run carries a copy of the copy's descriptor into a child of
///  its own until that child execs,
/// the scan counts that child as a program holding the copy,
/// and the copy stays for a reason that belongs to no code here
/// (issue 6542:
/// the control failed once in a threaded run of the `merge::` filter of a tree it does not change,
/// `349 passed; 1 failed`,
/// and passed in the three later runs of that tree,
/// `350 passed; 0 failed` each).
///  Measured on 2026-11-27 with that window widened to five seconds and another control of the module forking a
///  child whose `pre_exec` sleeps a second before it execs,
/// the second recovery answered `... still holds the copy open: PID 4024259 (merge::merge_is)`,
/// which is the name of the thread whose fork carried the descriptor
/// (`doc/troubleshooting/git-policy-cli-controls-that-arm-state-the-whole-process-shares.md`).
///  The wait for the program's end is the run's own,
/// not a quiet host's:
/// it lasts as long as the run keeps working,
///  and it says what it waited for and for how long when it gives up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// inAChildOfItsOwn(() => { write('f.txt', bytes); write(aside, bytes); keepCopy(aside); holder = sleep(stdin = open(aside)); await recover(...); expect(exists(aside)).toBe(true); await waitUntil(() => { holder.kill(); return holder.exited }); await recover(...); expect(exists(aside)).toBe(false); });
/// ```
#[test]
fn a_copy_a_program_still_holds_open_is_not_removed() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_copy_a_program_still_holds_open_is_not_removed",
        || {
            let world: World = world("merge-recovery-copy-held-open");
            let location: PathBuf = world.repo.join("f.txt");
            let aside: PathBuf = an_earlier_releases_name(location.as_path());
            let kept: &[u8] = b"same bytes\n";
            std::fs::write(aside.as_path(), kept).expect("the copy");
            std::fs::write(location.as_path(), kept)
                .expect("the person's file holds the same bytes");
            crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::keep_the_copy(
                world.git_dir.as_path(),
                location.as_path(),
                aside.as_path(),
            );
            let mut holder_command: std::process::Command = std::process::Command::new("sleep");
            holder_command.arg("120").stdin(std::process::Stdio::from(
                std::fs::File::open(aside.as_path()).expect("the copy's descriptor"),
            ));
            let mut holder: std::process::Child =
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut holder_command)
                    .expect("a program holding the copy open");
            let holder_id: u32 = holder.id();
            let mut said: Vec<u8> = Vec::new();
            let _first =
                recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
                    .expect("recovery");
            let text: String = String::from_utf8(said).expect("the notices are UTF-8");
            assert!(
                aside.exists(),
                "the copy a program holds open stays: {text}"
            );
            assert!(
                text.contains("holds the copy open"),
                "the line says why the copy stays: {text}"
            );
            assert!(
                text.contains(format!("PID {holder_id}").as_str()),
                "the line names the process that holds the copy, which is the one this control started ({holder_id}): {text}"
            );
            assert!(
                text.contains("sleep"),
                "the line names the command that holds the copy: {text}"
            );
            assert_eq!(
                std::fs::read(aside.as_path()).expect("the copy"),
                kept,
                "and its bytes are whole"
            );
            holder.kill().expect("the holder ends");
            // The end of a killed child is the kernel's and the scheduler's to make, so the control waits for it
            //  for as long as the run keeps working and names what it waited for when it gives up. The program sits in
            //  a cell because every look at it needs a borrow of it and the wait takes a closure that only reads.
            let the_program: std::cell::RefCell<std::process::Child> =
                std::cell::RefCell::new(holder);
            let ended: bool =
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until(&|| {
                    return the_program
                        .borrow_mut()
                        .try_wait()
                        .is_ok_and(|status| return status.is_some());
                });
            assert!(
                ended,
                "the program holding the copy (process {holder_id}) ended, which this control waited for through \
                 {:?} of the run showing no work; the copy it held is {}",
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::STILL_WORKING_WINDOW,
                aside.display()
            );
            let mut later: Vec<u8> = Vec::new();
            let _outcomes =
                recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut later)
                    .expect("recovery");
            let ending: String = String::from_utf8(later).expect("the notices are UTF-8");
            assert!(
                !aside.exists(),
                "the copy goes once nothing holds it open: {ending}"
            );
            assert!(
                ending.contains("removed"),
                "the line says the copy went: {ending}"
            );
            remove(world.parent.as_path());
        },
    );
}

/// Set or clear the executable bits of one fixture entry.
fn set_executable(
    path: &Path,
    executable: bool,
) {
    use std::os::unix::fs::PermissionsExt;
    let mode: u32 = if executable { 0o755 } else { 0o644 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("the mode of the fixture entry");
}

/// What:
///  A copy whose permissions the file at its path does not have stays,
///  and is named with that reason.
/// Why:
///  One run of bytes is not one file:
/// a copy that is executable where its path is not is the only executable copy of
///  those bytes,
/// and removing it loses the person's mode while the line says nothing of theirs was lost
/// (a Kimi K3.1 Pro review of `bc3d54f9cd`,
/// its sixth finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('f.txt', bytes, 0o644); write(aside, bytes, 0o755); keepCopy(aside); await recover(...); expect(exists(aside)).toBe(true); chmod('f.txt', 0o755); await recover(...); expect(exists(aside)).toBe(false);
/// ```
#[test]
fn a_copy_with_a_mode_the_path_does_not_have_stays() {
    let world: World = world("merge-recovery-copy-mode");
    let location: PathBuf = world.repo.join("f.txt");
    let aside: PathBuf = an_earlier_releases_name(location.as_path());
    std::fs::write(aside.as_path(), b"same bytes\n").expect("the copy");
    std::fs::write(location.as_path(), b"same bytes\n")
        .expect("the person's file holds the same bytes");
    set_executable(aside.as_path(), true);
    set_executable(location.as_path(), false);
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::keep_the_copy(
        world.git_dir.as_path(),
        location.as_path(),
        aside.as_path(),
    );
    let mut said: Vec<u8> = Vec::new();
    let _first = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(aside.exists(), "the only executable copy stays: {text}");
    assert!(
        text.contains("same permissions"),
        "the line says why the copy stays: {text}"
    );
    // The person makes their file executable, which is the end that line named.
    set_executable(location.as_path(), true);
    let mut later: Vec<u8> = Vec::new();
    let _outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut later)
        .expect("recovery");
    let ending: String = String::from_utf8(later).expect("the notices are UTF-8");
    assert!(
        !aside.exists(),
        "the copy goes once the path holds its bytes and its permissions: {ending}"
    );
    assert!(
        ending.contains("removed"),
        "the line says the copy went: {ending}"
    );
    remove(world.parent.as_path());
}

/// What:
///  A pipe standing where a copy's path belongs does not hold the command.
/// Why:
///  The decision about a copy compares the bytes of the file at its path,
/// and a pipe has none:
/// `git hash-object` on one
///  waits for a writer that may never come,
/// so a command that met a pipe never finished
/// (`AGENTS.md`,
/// "nothing
///  should ever wait forever or indefinitely").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(aside, bytes); mkfifo('f.txt'); keepCopy(aside); const answered = await within(5, recover(...)); expect(answered).toBe(true); expect(exists(aside)).toBe(true);
/// ```
#[test]
fn a_pipe_beside_a_path_does_not_hold_the_command() {
    let world: World = world("merge-recovery-pipe-beside-a-path");
    let location: PathBuf = world.repo.join("f.txt");
    let aside: PathBuf = an_earlier_releases_name(location.as_path());
    std::fs::write(aside.as_path(), b"same bytes\n").expect("the copy");
    std::fs::remove_file(location.as_path()).expect("the path the take emptied");
    let mut mkfifo: std::process::Command = std::process::Command::new("mkfifo");
    mkfifo.arg(&location);
    // What: the pipe is made under this control's own ceiling, so an `mkfifo` that never answers fails here.
    let made: std::process::Output =
        output_of_within_bound(&mut mkfifo, A_COMMAND_OF_THIS_CONTROL_IS_GIVEN)
            .expect("mkfifo starts");
    assert!(
        made.status.success(),
        "the pipe is made: {}",
        String::from_utf8_lossy(made.stderr.as_slice())
    );
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::keep_the_copy(
        world.git_dir.as_path(),
        location.as_path(),
        aside.as_path(),
    );
    let git_dir: PathBuf = world.git_dir.clone();
    let recovery_place: RecoveryPlace = place(&world);
    let deadline: std::time::Duration = std::time::Duration::from_secs(20);
    // A reading of the pipe waits for a writer that never comes, so the probe thread is not joined: one that cannot answer
    //  within the deadline is left to its wait and the control fails with what it has, because joining it here would hold this
    //  test on the very wait it forbids (`parallel_test_support::finished_within_at`).
    let answered: Option<Vec<u8>> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::finished_within_at(deadline, move || {
            let mut said: Vec<u8> = Vec::new();
            let _outcomes =
                recover_interrupted_merges(&recovery_place, git_dir.as_path(), &mut said)
                    .expect("recovery");
            return said;
        });
    let Some(said) = answered else {
        panic!("a command did not answer within {deadline:?} for a pipe beside a copy");
    };
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(
        aside.exists(),
        "the copy stays: a pipe holds no bytes to compare: {text}"
    );
    remove(world.parent.as_path());
}
