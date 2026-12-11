//! What:
//!  Controls for the sweep a service runs before it lands and when it starts:
//!  the owed index record of the worktree it serves whose named index file is gone is settled,
//!  the line about it names everything the record held,
//!  a development run that serves any worktree settles nothing,
//!  and `git monochromatic-git-policy-cli doctor` leaves the same state exactly as it found it.
//! Why:
//!  The settlement is the service's alone: `doctor` is read-only,
//!  and a record is renamed away by the one program that installs index updates.
//!  A record whose settlement no line names is one a person cannot find afterwards,
//!  because the file and the index it held are gone with the rename.
//!  And a sweep that never reached the records of its own worktree would leave the record for ever
//!  while every control of the settlement itself passed (issue 6657).

use super::*;
use crate::the_background_commit_helper::landing_commits::owed_index_record_report::owed_index_record_lines;
use crate::the_background_commit_helper::landing_commits::owed_index_update::write;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::Owed;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::directory_of;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::path_of;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::Path;
use std::path::PathBuf;

/// The branch every record here names.
const THE_BRANCH: &str = "refs/heads/main";

/// The batch number every record here is filed under.
const BATCH: u64 = 7;

/// The file the record's landing changed.
const THE_LANDED_FILE: &str = "landed.txt";

/// One control's own repository,
/// the journal a service of it reads,
/// and the commit `main` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = { root, repository, gitDir, journal, head };
/// ```
struct World {
    /// This control's fixture directory.
    root: PathBuf,
    /// The worktree whose records the sweep settles.
    repository: PathBuf,
    /// That worktree's own Git directory.
    git_dir: PathBuf,
    /// Where a service of this worktree keeps its journal.
    journal: PathBuf,
    /// The commit `main` names,
    /// which the record here landed.
    head: String,
}

impl Drop for World {
    fn drop(&mut self) {
        remove(self.root.as_path());
    }
}

/// The repository,
/// journal and landing commit of one control.
fn world(name: &str) -> World {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repository.join(".git");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    let head: String = git_text(repository.as_path(), &["rev-parse", "HEAD"]);
    return World {
        root,
        repository,
        git_dir,
        journal,
        head,
    };
}

/// The context the sweep runs in.
fn context_of(world: &World) -> LandContext {
    let mut git: GitContext = git_context();
    git.common_dir = Some(world.git_dir.clone());
    return LandContext {
        git,
        journal: world.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
}

/// What:
///  The record of a landing a checkout made before it moved,
///  carried into the Git directory the checkout keeps now.
/// Why:
///  This is the state issue 6657 names:
///  the record stands where the checkout is now,
///  and every path it holds names the place it stood before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = write(recordOf(earlier, landed)); renameInto(directoryOf(gitDir), path);
/// ```
fn record_carried_into(world: &World) -> PathBuf {
    let earlier: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = Owed {
        seq: BATCH,
        repository: earlier.clone(),
        git_dir: earlier.join(".git"),
        index: earlier.join(".git").join("index"),
        reference: String::from(THE_BRANCH),
        old: String::from("the value the branch held before the landing"),
        new: world.head.clone(),
        paths: vec![THE_LANDED_FILE.as_bytes().to_vec()],
        derived: false,
    };
    let written: PathBuf =
        write(&owed).expect("the record is written where the landing writes one");
    std::fs::create_dir_all(directory_of(world.git_dir.as_path()))
        .expect("the owed folder of this place");
    let path: PathBuf = directory_of(world.git_dir.as_path())
        .join(written.file_name().expect("the record's own name"));
    std::fs::rename(written.as_path(), path.as_path())
        .expect("the checkout moved with its records");
    return path;
}

/// What:
///  Every name the owed folder holds, with the bytes of each,
///  so a control can prove a report changed nothing of it.
/// Why:
///  A report that removed a settled name or rewrote a record would show as a different list or different bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = readdirSync(folder).map(name => [name, readFileSync(join(folder, name))]);
/// ```
fn folder_as_it_stands(git_dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let Ok(read) = std::fs::read_dir(directory_of(git_dir)) else {
        return entries;
    };
    for entry in read.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let bytes: Vec<u8> = std::fs::read(entry.path()).expect("each record is read as it stands");
        entries.push((name, bytes));
    }
    entries.sort();
    return entries;
}

/// What:
///  The lines the sweep of a service writes,
///  and the reports its recovery answered.
/// Why:
///  A settlement is the only record of what it settled,
///  so a control reads the line the service wrote rather than a value the code under test also returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { reports, lines } = withEntries(() => settleOpenBatches(context, None, Some(gitDir)));
/// ```
fn swept(
    context: &LandContext,
    git_dir: &Path,
) -> (usize, Vec<Captured>) {
    let mut reports: usize = 0;
    let captured: Vec<Captured> = entries_of(|| {
        reports = settle_open_batches(context, None, Some(git_dir)).len();
    });
    return (reports, captured);
}

/// What:
///  The sweep settles the delivered record of the worktree it serves,
///  and its one line names the batch,
///  the branch,
///  the landing,
///  the index the record owed and the record's own file.
/// Why:
///  The rename is the whole of what a person can read afterwards,
///  so a line that named only the batch would leave the index and the file unknowable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { lines } = swept(context, gitDir); expect(lines[0].message).toContain(`batch=${BATCH}`); expect(recordPath).not.toBeExisting();
/// ```
#[test]
fn the_sweep_settles_a_delivered_record_and_says_what_it_settled() {
    let world: World = world("sweep-settles-delivered-record");
    let path: PathBuf = record_carried_into(&world);
    let (reports, captured): (usize, Vec<Captured>) =
        swept(&context_of(&world), world.git_dir.as_path());
    assert_eq!(reports, 0, "no batch of the journal was open");
    assert!(!path.exists(), "the record's owed name is gone");
    assert!(
        !crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::settled_path_of(
            world.git_dir.as_path(),
            BATCH
        )
        .exists(),
        "the settlement leaves no settled name behind"
    );
    let lines: Vec<String> = captured
        .iter()
        .map(|entry| return entry.message.clone())
        .filter(|message| return message.contains("settled the owed index record"))
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "the sweep says the one settlement it made: {captured:?}"
    );
    let line: &String = &lines[0];
    for named in [
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
            world.repository.as_path(),
        ),
        format!("batch={BATCH}"),
        format!("reference={THE_BRANCH}"),
        format!("landed={}", world.head),
        // The record's own file is the last thing the rename leaves, so the line carries it whole.
        format!("record={}", path.display()),
    ] {
        assert!(
            line.contains(named.as_str()),
            "the line names {named}: {line}"
        );
    }
    assert!(
        line.contains(" index=") && !line.contains("index= at_ms"),
        "the line names the index the record owed: {line}"
    );
}

/// What:
///  A development run that serves any worktree settles nothing,
///  because nothing names whose records are its own.
/// Why:
///  Settling a record is a rename in one worktree's Git directory,
///  and a run that serves no worktree has no answer to whose it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settleOpenBatches(context, None, undefined); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_sweep_that_serves_no_worktree_settles_nothing() {
    let world: World = world("sweep-serves-no-worktree");
    let path: PathBuf = record_carried_into(&world);
    let reports = settle_open_batches(&context_of(&world), None, None);
    assert!(reports.is_empty(), "no batch of the journal was open");
    assert!(
        path.exists(),
        "the record is left where it is when no worktree is named"
    );
}

/// What:
///  `git monochromatic-git-policy-cli doctor` names the delivered record and leaves the folder exactly as it found it.
/// Why:
///  The report is the answer to "what stands on disk",
///  and a report that removed the settled name or rewrote a record would answer a question nobody asked
///  with a change nobody made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = folder(gitDir); const lines = owedIndexRecordLines(gitDir); expect(folder(gitDir)).toEqual(before); expect(lines).toContain(`batch ${BATCH}`);
/// ```
#[test]
fn the_doctor_names_the_record_and_changes_nothing() {
    let world: World = world("sweep-doctor-is-read-only");
    let path: PathBuf = record_carried_into(&world);
    let settled_remain: PathBuf = crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::settled_path_of(
        world.git_dir.as_path(),
        BATCH + 1,
    );
    std::fs::write(settled_remain.as_path(), b"").expect("a settled name a kill left behind");
    let before: Vec<(String, Vec<u8>)> = folder_as_it_stands(world.git_dir.as_path());
    let lines: String = owed_index_record_lines(world.git_dir.as_path());
    assert!(
        lines.contains(
            format!("batch {BATCH} still holds the index update of {THE_BRANCH}").as_str()
        ),
        "the report names the record: {lines}"
    );
    assert!(
        lines.contains(path.display().to_string().as_str()),
        "the report names the record's own file: {lines}"
    );
    assert_eq!(
        folder_as_it_stands(world.git_dir.as_path()),
        before,
        "the report changed nothing of the folder it read"
    );
    assert!(
        path_of(world.git_dir.as_path(), BATCH).exists(),
        "the record is still owed after the report"
    );
    assert!(
        settled_remain.exists(),
        "a settled name the report found is left where it was"
    );
}
