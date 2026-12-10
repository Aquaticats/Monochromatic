//! What:
//! The copy an interrupted `git worktree add` still owes:
//! the next command makes it from the source the record names,
//! never over something the worktree gained,
//! and a copy that cannot be made is named on every later command with what ended it.
//! Why:
//! A worktree that stands without its source's ignored files looks ordinary and holds less than the source ignores;
//! a person who must remove it and add it again loses the work they already did there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { repo, destination } = await interruptedAdd('name'); toldIn(common, destination); expect(read(destination, 'cache/data')).toEqual('payload');
//! ```

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::the_copy_owner_of_a_process_that_was_killed::dead_copy_owner;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::{
    Binding,
    OwedCopy,
    OwedSelection,
};
#[cfg(test)]
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_interrupted_add_settlement::registration_directory;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_settling::settle_unfilled;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery::recover_pending_worktree_copies;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::stage_claims_exist;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_record::read_claim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_reading::unfilled_records_exist;
use std::os::unix::fs::PermissionsExt;

/// What:
/// A repository whose `cache/` is ignored,
/// with a worktree Git registered with a whole checkout and no ignored state,
/// and the claim an add killed before its copy ran leaves.
/// Why:
/// That is exactly the state a kill between real Git's checkout and the copy's own records leaves,
/// so a control starts from the state a kill produces instead of racing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repository(root, 'repo'); write(repo, 'cache/data', 'payload'); commit(repo); git(repo, ['worktree', 'add', '-b', 'topic', '../topic']); claimStageForAddAsOwing({ common, destination, owner: deadCopyOwner(), owed }).forget();
/// ```
fn interrupted_add(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir_all(repo.join("cache")).expect("cache");
    std::fs::write(repo.join("cache/data"), b"payload").expect("data");
    git(repo.as_path(), &["add", ".gitignore"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=ignored"]);
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let destination: PathBuf =
        std::fs::canonicalize(root.join("topic")).expect("canonical destination");
    interrupted_add_owing(repo.as_path(), destination.as_path());
    return (root, repo, destination);
}

/// What:
/// The claim an add killed just after its checkout leaves for one destination.
/// Why:
/// The destination and the ignored-state copy the add owed are the whole record,
/// and a control writes it rather than racing a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owed = { source: canonical(repo), selection: 'main-checkout' }; const claim = await claimStageForAddAsOwing({ common, destination, owner: deadCopyOwner(), owed }); claim.forget();
/// ```
fn interrupted_add_owing(
    repo: &Path,
    destination: &Path,
) {
    let source: PathBuf = std::fs::canonicalize(repo).expect("canonical source");
    let owed: OwedCopy = OwedCopy {
        source,
        selection: OwedSelection::MainCheckout,
    };
    let claim: StageClaim =
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
            repo.join(".git").as_path(),
            destination,
            &dead_copy_owner(),
            Some(&owed),
        )
        .expect("claim");
    // The process dies here: neither record is released nor dropped cleanly.
    std::mem::forget(claim);
}

/// The one claim an interrupted add left under a journal root.
fn claim_path_of(root: &Path) -> PathBuf {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root)
        .expect("records")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .filter(|path| {
            return path.extension().is_some_and(|extension| {
                return extension == "stage";
            });
        })
        .collect();
    found.sort();
    return found.first().expect("a claim").clone();
}

/// What:
///  How far apart a control places a claim and the entries around it.
/// Why:
///  A filesystem may keep its moments to a coarse step,
///  so the two instants a control compares are a minute apart and no
///  rounding can make one look like the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOMENTS_APART_MILLIS = 60_000;
/// ```
const MOMENTS_APART_MILLIS: u64 = 60_000;

/// What:
///  The moment the one claim an interrupted add left was written.
/// Why:
///  Whether a destination entry was written before or after the copy was claimed is read from the claim file's own
///  moment,
///  and a control that places an entry around it names that moment rather than guessing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimMomentOf = (common) => statSync(claimPathOf(journalRoot(common))).mtime;
/// ```
fn claim_moment_of(common: &Path) -> std::time::SystemTime {
    let claim: PathBuf = claim_path_of(
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root(common).as_path(),
    );
    return std::fs::metadata(claim.as_path())
        .expect("the claim's own file")
        .modified()
        .expect("the moment the claim was written");
}

/// What:
///  Sets the moment a file was last written.
/// Why:
///  No control can race a real program against a claim,
///  so the control writes the moments the installation reads;
///  the file's bytes stay exactly what the worktree holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeFileAt = (path, moment) => utimesSync(path, { atime: moment, mtime: moment });
/// ```
fn write_file_at(
    path: &Path,
    moment: std::time::SystemTime,
) {
    let held: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the file to place in time");
    held.set_modified(moment).expect("the moment");
}

/// What:
///  A worktree a program wrote an ignored path into after its copy was claimed gets its copy:
///  the copy finishes,
///  the program's bytes stay,
///  one line names the entry the copy kept,
///  and no later command names the worktree.
/// Why:
///  This is the state issue 6339's second comment recorded on 2026-11-27:
/// a build wrote the worktree's own `.cache/cargo-shadow/...` while the ignored-state copy was still owed,
/// the copy could never finish,
/// and every command of every session named that worktree for the worktree's whole life.
/// The question that comment left open is whether the copy could skip an entry the worktree wrote itself,
/// and this control is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, destination } = interruptedAdd('owed-copy-written-after-claim'); write('cache/data', 'what the build wrote'); writeFileAt('cache/data', claimMomentOf(common) + MOMENTS_APART); const said = toldIn(common, destination); expect(read('cache/data')).toEqual('what the build wrote'); expect(said).toContain('kept 1 ignored entry');
/// ```
#[test]
fn a_copy_finishes_in_a_worktree_something_wrote_after_its_claim() {
    let (root, repo, destination) = interrupted_add("owed-copy-written-after-claim");
    let common: PathBuf = repo.join(".git");
    // A second ignored entry in the source, so the control sees the copy install what the worktree did not write.
    std::fs::write(repo.join("cache/second"), b"also copied").expect("a second ignored entry");
    std::fs::create_dir_all(destination.join("cache")).expect("cache");
    let written: PathBuf = destination.join("cache/data");
    std::fs::write(written.as_path(), b"what the build wrote").expect("the program's file");
    // The claim was written first and the program's file after it, which is the state a build leaves in a worktree
    //  whose copy is still owed.
    write_file_at(
        written.as_path(),
        claim_moment_of(common.as_path()) + std::time::Duration::from_millis(MOMENTS_APART_MILLIS),
    );
    let said: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(written.as_path()).expect("kept"),
        b"what the build wrote",
        "the copy never replaces an entry the worktree wrote after its claim: {said}"
    );
    assert!(
        said.contains("finished the ignored-state copy an interrupted `git worktree add` owed"),
        "the copy finishes: {said}"
    );
    assert!(
        said.contains("kept 1 ignored entry") && said.contains("\"cache/data\""),
        "one line names the entry the copy kept: {said}"
    );
    assert!(
        !unfilled_records_exist(common.as_path()).expect("records"),
        "no record names the worktree as one whose ignored files are missing: {said}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "the claim and the records beside it go with the copy: {said}"
    );
    assert_eq!(
        std::fs::read(destination.join("cache/second")).expect("the rest of the copy"),
        b"also copied",
        "every entry the worktree did not write is installed: {said}"
    );
    assert_eq!(
        told_in(common.as_path(), destination.as_path()),
        "",
        "no later command says anything about that worktree"
    );
    remove(root.as_path());
}

/// The notices one recovery pass printed,
/// followed by what the next pass says.
fn told_in(
    common: &Path,
    worktree_root: &Path,
) -> String {
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common,
        RecoveryDestinations::OnlyThisWorktree(worktree_root),
        &git_context(),
        &mut said,
    )
    .expect("the recovery pass");
    return String::from_utf8_lossy(said.as_slice()).into_owned();
}

/// An interrupted add's worktree is filled by the next command,
/// from the source its record names,
/// and its records go.
#[test]
fn the_next_command_makes_the_copy_an_interrupted_add_owed() {
    let (root, repo, destination) = interrupted_add("owed-copy-made");
    assert!(
        !destination.join("cache/data").exists(),
        "Git's own checkout writes no ignored file"
    );
    let said: String = told_in(repo.join(".git").as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload"
    );
    let shown: String =
        crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(destination.to_string_lossy().as_ref());
    assert!(
        said.contains("finished the ignored-state copy an interrupted `git worktree add` owed")
            && said.contains(shown.as_str()),
        "the line names the worktree it filled: {said}"
    );
    assert!(
        !stage_claims_exist(repo.join(".git").as_path()).expect("claims"),
        "the claim and its records go"
    );
    assert!(
        !unfilled_records_exist(repo.join(".git").as_path()).expect("records"),
        "and nothing promises a missing file"
    );
    assert_eq!(
        told_in(repo.join(".git").as_path(), destination.as_path()),
        "",
        "the next command has nothing left to say"
    );
    remove(root.as_path());
}

/// What an ignored entry the worktree held before its copy was claimed stops:
/// the copy never replaces it,
/// the person's bytes stay,
/// and every later command names the entry that differs.
/// The stage was whole when this copy failed,
/// so a second attempt would pay for the whole stage again and stop at the same entry:
/// the record says nothing tries it again,
/// and the line names the way that loses nothing.
/// The entry's own moment is placed before the claim's here,
/// because an entry something wrote after the claim is kept and the copy finishes
/// (`a_copy_finishes_in_a_worktree_something_wrote_after_its_claim`).
#[test]
fn a_copy_that_would_replace_what_the_worktree_held_before_the_claim_is_named_with_the_entry_instead()
 {
    let (root, repo, destination) = interrupted_add("owed-copy-differs");
    let common: PathBuf = repo.join(".git");
    std::fs::create_dir_all(destination.join("cache")).expect("cache");
    let written: PathBuf = destination.join("cache/data");
    std::fs::write(written.as_path(), b"work started here").expect("their work");
    write_file_at(
        written.as_path(),
        claim_moment_of(common.as_path()) - std::time::Duration::from_millis(MOMENTS_APART_MILLIS),
    );
    let said: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(written.as_path()).expect("the person's file"),
        b"work started here",
        "nothing the worktree held before the claim is replaced"
    );
    assert!(
        said.contains("holds less than")
            && said.contains("differing destination entry")
            && said.contains("git worktree remove --force")
            && said.contains("minus `-b`"),
        "the line names the worktree, the entry that differs and the way that loses nothing: {said}"
    );
    assert!(
        unfilled_records_exist(repo.join(".git").as_path()).expect("records"),
        "the record that names the unfilled worktree stays"
    );
    // The same words come again, and no command stages the source again trying what just failed.
    let again: String = told_in(repo.join(".git").as_path(), destination.as_path());
    assert!(
        again.contains("holds less than") && again.contains("differing destination entry"),
        "every later command says which entry differs: {again}"
    );
    assert!(
        !stage_claims_exist(repo.join(".git").as_path()).expect("claims"),
        "the claim is settled, so nothing pays for that stage again"
    );
    remove(root.as_path());
}

/// What:
/// A copy whose staging failed for a cause the person removed is made by the next command,
/// which is what an earlier release did for every failure and what a record that says so promises.
/// Why:
/// The release that made every failure final also made the failures a person fixes in a minute final:
/// a directory the copy could not make its stage in,
/// a full disk,
/// a file the person then removed.
/// The ceiling is the one cause no second attempt escapes,
/// and a failure after the stage was whole is the other,
/// because a second attempt would pay for that whole stage again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(root, 0o500); expect(toldIn(common, destination)).toContain('tries that copy again'); chmod(root, 0o700); toldIn(common, destination); expect(read(destination, 'cache/data')).toEqual('payload');
/// ```
#[test]
fn a_copy_whose_staging_failed_for_a_mended_cause_is_made_by_the_next_command() {
    let (root, repo, destination) = interrupted_add("owed-copy-mended-cause");
    let common: PathBuf = repo.join(".git");
    // What: the folder the stage is made in, closed to writes for the first command.
    // Why: it is a cause of a staging failure that one command removes, and a cause the person can remove the same way.
    std::fs::set_permissions(root.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("the fixture root closed to writes");
    let said: String = told_in(common.as_path(), destination.as_path());
    assert!(
        said.contains("holds less than"),
        "the copy that could not be staged is named: {said}"
    );
    assert!(
        said.contains("tries that copy again"),
        "and the record promises the attempt that mends it: {said}"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing was installed while the cause stood"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the claim stays, because it is what makes the second attempt: {said}"
    );
    std::fs::set_permissions(root.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the fixture root writable again");
    let again: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload",
        "the next command makes the copy once the cause is gone: {again}"
    );
    assert!(
        !unfilled_records_exist(common.as_path()).expect("records"),
        "and nothing promises a missing file any more: {again}"
    );
    remove(root.as_path());
}

/// A record whose source is not a worktree of this repository any more ends the copy with that reason,
/// so no command stages from a path that is no source.
#[test]
fn a_source_that_is_no_worktree_ends_the_copy_with_the_reason() {
    let root: PathBuf = fixture("owed-copy-source-gone");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir_all(repo.join("cache")).expect("cache");
    std::fs::write(repo.join("cache/data"), b"payload").expect("data");
    git(repo.as_path(), &["add", ".gitignore"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=ignored"]);
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let destination: PathBuf =
        std::fs::canonicalize(root.join("topic")).expect("canonical destination");
    // The worktree the state would come from was removed after the add was killed.
    let gone: PathBuf = root.join("gone");
    std::fs::create_dir_all(gone.as_path()).expect("a path that is no worktree");
    let owed: OwedCopy = OwedCopy {
        source: std::fs::canonicalize(gone.as_path()).expect("canonical"),
        selection: OwedSelection::Ignored,
    };
    let claim: StageClaim =
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
            repo.join(".git").as_path(),
            destination.as_path(),
            &dead_copy_owner(),
            Some(&owed),
        )
        .expect("claim");
    std::mem::forget(claim);
    let said: String = told_in(repo.join(".git").as_path(), destination.as_path());
    assert!(
        said.contains("no longer a worktree of this repository"),
        "the line says why nothing was copied: {said}"
    );
    assert!(
        told_in(repo.join(".git").as_path(), destination.as_path())
            .contains("no longer a worktree of this repository"),
        "and every later command says the same"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing was staged from a path that is no worktree"
    );
    assert!(
        unfilled_records_exist(repo.join(".git").as_path()).expect("records"),
        "the worktree stays named"
    );
    remove(root.as_path());
}

/// What:
/// A record whose source was removed altogether ends the copy with the unfilled record and its reason,
/// so the worktree is named on every later command instead of promising a copy no command can make.
/// Why:
/// The listing that decides whether a source is registered runs inside the source's own directory,
/// so a source that is not there any more cannot even be asked;
/// before this it left the claim and a line saying the copy was still owed,
/// which the first command in that worktree never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owed = { source: join(root, 'gone'), selection: 'ignored' }; claimStageForAddAsOwing(...); const said = toldIn(common, destination); expect(said).toMatch(/no longer a worktree/); expect(unfilledRecordsExist(common)).toBe(true);
/// ```
#[test]
fn a_source_whose_directory_was_removed_ends_the_copy_with_the_unfilled_record() {
    let root: PathBuf = fixture("owed-copy-source-directory-gone");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir_all(repo.join("cache")).expect("cache");
    std::fs::write(repo.join("cache/data"), b"payload").expect("data");
    git(repo.as_path(), &["add", ".gitignore"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=ignored"]);
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let destination: PathBuf =
        std::fs::canonicalize(root.join("topic")).expect("canonical destination");
    let common: PathBuf = repo.join(".git");
    // The worktree the add was copying from was removed with its directory, as `git worktree remove` alone
    //  does not: nothing is there to be asked about.
    let source: PathBuf = std::fs::canonicalize(root.as_path())
        .expect("canonical")
        .join("removed-source");
    std::fs::create_dir(source.as_path())
        .expect("a source that is removed after the add was killed");
    let owed: OwedCopy = OwedCopy {
        source: source.clone(),
        selection: OwedSelection::Ignored,
    };
    let claim: StageClaim =
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
            common.as_path(),
            destination.as_path(),
            &dead_copy_owner(),
            Some(&owed),
        )
        .expect("claim");
    std::mem::forget(claim);
    std::fs::remove_dir(source.as_path()).expect("the source's directory is gone");
    let said: String = told_in(common.as_path(), destination.as_path());
    assert!(
        said.contains("no longer a worktree of this repository"),
        "the line says why nothing was copied: {said}"
    );
    assert!(
        unfilled_records_exist(common.as_path()).expect("records"),
        "the worktree stays named by a durable record: {said}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "and the claim that would stage it again is settled"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing was staged from a path that is no worktree"
    );
    let again: String = told_in(common.as_path(), destination.as_path());
    assert!(
        again.contains("no longer a worktree of this repository"),
        "every later command says the reason: {again}"
    );
    assert!(
        !again.contains("git worktree add") || again.contains("remove --force"),
        "and names the commands that settle it: {again}"
    );
    remove(root.as_path());
}

/// What:
/// When the unfilled record cannot be written,
/// the claim and its record are still there,
/// so the worktree is still named.
/// Why:
/// A command can be killed between the record and the claim,
/// and the record's own write can fail;
/// both are the same order,
/// and a claim settled first would leave nothing at all on disk,
/// so no later command could tell that worktree from a whole one.
/// The settlement is called directly,
/// so a record that cannot be read cannot make the pass fail before the order it is asked about is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(unfilledPathOf(claim)); const refused = settleUnfilled(add, reason); expect(refused).toBeInstanceOf(Error); expect(existsSync(claim)).toBe(true);
/// ```
#[test]
fn an_unfilled_record_that_cannot_be_written_keeps_the_claim_that_names_the_worktree() {
    let (root, repo, destination) = interrupted_add("owed-copy-unfilled-unwritable");
    let common: PathBuf = repo.join(".git");
    let claim_path: PathBuf = claim_path_of(journal_root(common.as_path()).as_path());
    let (container, _owner) = read_claim(claim_path.as_path())
        .expect("claim")
        .expect("named");
    let add = owed_add_of(claim_path.as_path(), container.as_path()).expect("the add's own state");
    // A directory at the record's own name makes the write fail the way a full or closed filesystem does:
    //  a rename publishes nothing onto a directory.
    let record: PathBuf =
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::unfilled_path_of(
            claim_path.as_path(),
        );
    std::fs::create_dir(record.as_path()).expect("a record name a write cannot take");
    let refused: Result<Option<String>, crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError> =
        settle_unfilled(
            &add,
            "the source is gone",
            crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt::Never,
        );
    assert!(
        refused.is_err(),
        "the record that cannot be written is a failure this pass reports: {refused:?}"
    );
    assert!(
        claim_path.exists(),
        "the claim stays, so every later command still names the worktree"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "and so does the record beside it"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing was staged"
    );
    remove(root.as_path());
}

/// What:
/// A copy that is given up writes the record that names the worktree before it settles the claim.
/// Why:
/// The record is the only durable line that names a worktree holding less than its source ignores;
/// the claim settled first would leave a kill between the two with nothing at all,
/// so the order is part of what the settlement promises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = settleUnfilled(add, 'the source is gone'); expect(notice).toBeUndefined(); expect(existsSync(record)).toBe(true); expect(existsSync(claim)).toBe(false);
/// ```
#[test]
fn a_settled_unfilled_copy_writes_the_record_before_it_settles_the_claim() {
    let (root, repo, destination) = interrupted_add("owed-copy-unfilled-record-first");
    let common: PathBuf = repo.join(".git");
    let claim_path: PathBuf = claim_path_of(journal_root(common.as_path()).as_path());
    let (container, _owner) = read_claim(claim_path.as_path())
        .expect("claim")
        .expect("named");
    let add = owed_add_of(claim_path.as_path(), container.as_path()).expect("the add's own state");
    let record: PathBuf =
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::unfilled_path_of(
            claim_path.as_path(),
        );
    let notice: Option<String> = settle_unfilled(
        &add,
        "the source is gone",
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt::Never,
    )
    .expect("settled");
    assert!(
        notice.is_none(),
        "the record's own line is what names the worktree: {notice:?}"
    );
    assert!(
        record.exists(),
        "the record that names the worktree is written"
    );
    assert!(
        !claim_path.exists(),
        "and the claim that would stage the source again is settled"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing was staged"
    );
    remove(root.as_path());
}

/// What:
/// The container the copy clears for itself,
/// and the two it refuses to touch.
/// Why:
/// A copy creates its container and then records the registration it fills,
/// so a kill between the two leaves an empty container nothing in it can be lost from;
/// a container holding an entry nothing proves the copy made,
/// and one whose binding names another worktree,
/// are never the copy's to remove.
/// These lines ask that judgement where it is made,
/// because a command that meets such a stage also reaps it once the process that made it is proved gone (`worktree_copy_stage_reaping_proof_and_words.rs`),
/// which is another question with its own control below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(clearTheOwnStage(empty, destination)).toBe(true); expect(clearTheOwnStage(holding, destination)).toBe(false);
/// ```
#[test]
fn the_copy_clears_only_a_stage_it_proves_is_its_own() {
    let (root, repo, destination) = interrupted_add("owed-copy-stage");
    let common: PathBuf = repo.join(".git");
    let records: PathBuf = journal_root(common.as_path());
    let (container, _owner) = read_claim(claim_path_of(records.as_path()).as_path())
        .expect("claim")
        .expect("named");
    // The empty container a kill between the container's creation and its binding record leaves.
    std::fs::create_dir(container.as_path()).expect("the stage the kill left");
    std::fs::set_permissions(
        container.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("private stage");
    assert!(
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_proofs::clear_the_own_stage(
            container.as_path(),
            destination.as_path()
        )
        .expect("asked"),
        "a container holding nothing can lose nothing, so the copy clears it"
    );
    assert!(!container.exists(), "and the container is gone");
    // A container holding an entry nothing proves the copy made is not the copy's.
    std::fs::create_dir_all(container.join("payload")).expect("the stage a kill left half filled");
    std::fs::set_permissions(
        container.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("private stage");
    std::fs::write(container.join("payload/mine.txt"), b"a person's file")
        .expect("a file nothing proves");
    assert!(
        !crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_proofs::clear_the_own_stage(
            container.as_path(),
            destination.as_path()
        )
        .expect("asked"),
        "a container holding an entry nothing proves is the copy's own is not cleared"
    );
    assert_eq!(
        std::fs::read(container.join("payload/mine.txt")).expect("the file stays"),
        b"a person's file"
    );
    // The next command removes the folder all the same once the process that made it is proved gone, and the one after
    // it makes the copy the add owes from the source rather than from the folder: the two questions are different, and
    // the folder is no longer a name this copy has to clear.
    let emptied: String = told_in(common.as_path(), destination.as_path());
    assert!(
        !container.exists(),
        "the stage of a proved-gone maker goes: {emptied}"
    );
    let copied: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload",
        "and the copy is made from the source: {copied}"
    );
    remove(root.as_path());
}

/// The stage of another worktree's copy is never cleared by this one,
/// and the copy's own binding is what lets it clear a container holding a payload.
#[test]
fn a_stage_bound_to_another_destination_is_not_this_copy_s_own() {
    let (root, repo, destination) = interrupted_add("owed-copy-stage-other-binding");
    let common: PathBuf = repo.join(".git");
    let records: PathBuf = journal_root(common.as_path());
    let (container, _owner) = read_claim(claim_path_of(records.as_path()).as_path())
        .expect("claim")
        .expect("named");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "other", "../other"],
    );
    let other: PathBuf = std::fs::canonicalize(root.join("other")).expect("canonical other");
    std::fs::create_dir(container.as_path()).expect("the stage the kill left");
    std::fs::set_permissions(
        container.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("private stage");
    let other_binding: Binding =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(common.as_path(), other.as_path())
            .expect("bound")
            .binding;
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::record_stage_binding(
        container.as_path(),
        &other_binding,
    )
    .expect("recorded");
    assert!(
        !crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_proofs::clear_the_own_stage(
            container.as_path(),
            destination.as_path()
        )
        .expect("asked"),
        "a container bound to another destination is not this copy's"
    );
    assert!(container.exists(), "and it is left where it is");
    let binding: Binding = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(
        common.as_path(),
        destination.as_path(),
    )
    .expect("bound")
    .binding;
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::record_stage_binding(
        container.as_path(),
        &binding,
    )
    .expect("recorded");
    assert!(
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_proofs::clear_the_own_stage(
            container.as_path(),
            destination.as_path()
        )
        .expect("asked"),
        "a container bound to this copy's own destination is its own to clear"
    );
    assert!(!container.exists(), "and it goes before the copy fills it");
    remove(root.as_path());
}

/// The copy fills one worktree,
/// so only a command in that worktree makes it:
/// a command in another linked worktree of the same repository names the worktree that is short of files and starts nothing.
/// Why:
/// Before this,
/// any command of the repository finished the copy and waited for it:
/// 63.5 s for a `git merge` and 119.8 s for a `git push` in another worktree,
/// silently,
/// after an add was killed while copying 15,151 ignored entries (`doc/planning/cli-git-owed-copy-off-other-commands-path.md`).
#[test]
fn a_command_in_another_worktree_leaves_the_copy_to_the_worktree_it_fills() {
    let (root, repo, destination) = interrupted_add("owed-copy-other-worktree");
    let common: PathBuf = repo.join(".git");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "other", "../other"],
    );
    let other: PathBuf = std::fs::canonicalize(root.join("other")).expect("canonical other");
    let said: String = told_in(common.as_path(), other.as_path());
    assert!(
        !destination.join("cache/data").exists(),
        "a command in another worktree writes nothing into a worktree it does not run in"
    );
    assert!(
        !said.contains("finishing the ignored-state copy"),
        "and it starts no copy: {said}"
    );
    let shown: String =
        crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(destination.to_string_lossy().as_ref());
    assert!(
        said.contains(shown.as_str()),
        "the line names the worktree that is short of files: {said}"
    );
    assert!(
        said.contains(
            "the first command run in that worktree makes it, and this command does not wait for it"
        ),
        "the line says who makes it and that nothing waits here: {said}"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the claim stays for that worktree's own command"
    );
    assert!(
        !unfilled_records_exist(common.as_path()).expect("records"),
        "nothing was given up on"
    );
    // The worktree's own first command makes it, and the line names what it is about to do before it starts.
    let made: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload"
    );
    assert!(made.contains("finished the ignored-state copy"), "{made}");
    remove(root.as_path());
}

/// The command that finishes a copy names it before the first entry is read,
/// so the wait it takes is never silent,
/// and says what ends it.
#[test]
fn the_worktrees_own_command_says_what_it_waits_for_before_it_starts() {
    let (root, repo, destination) = interrupted_add("owed-copy-named");
    let said: String = told_in(repo.join(".git").as_path(), destination.as_path());
    let first: &str = said.lines().next().expect("a line");
    let shown: String =
        crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(destination.to_string_lossy().as_ref());
    assert!(
        first.contains("finishing the ignored-state copy an interrupted `git worktree add` owed"),
        "{said}"
    );
    assert!(first.contains(shown.as_str()), "{said}");
    assert!(
        first
            .contains("because this command runs in that worktree and its files are missing there"),
        "{said}"
    );
    assert!(
        first.contains("it stops at the ceiling one command holds for a copy it did not start"),
        "{said}"
    );
    assert!(
        said.contains("finished the ignored-state copy"),
        "and the finished line follows it: {said}"
    );
    remove(root.as_path());
}

/// The line that says the copy is being made ends at its own end,
/// so the line that says it finished is a line of its own.
///
/// What holds it:
/// the notice written before the first entry is read is written as a line,
/// not as text the next notice continues.
///
/// Why:
/// The sentence a person reads about a copy that finished began in the middle of the line before it (the alpha.56 read's L5):
/// `… for a copy it did not start.monochromatic-git-policy-cli: finished …`.
#[test]
fn the_line_that_says_the_copy_is_being_made_is_a_line_of_its_own() {
    let (root, repo, destination) = interrupted_add("owed-copy-line-of-its-own");
    let said: String = told_in(repo.join(".git").as_path(), destination.as_path());
    let first: &str = said.lines().next().expect("a line");
    assert!(
        first.contains("finishing the ignored-state copy an interrupted `git worktree add` owed"),
        "the line names the copy this command makes: {said}"
    );
    assert!(
        !first.contains("finished the ignored-state copy"),
        "the line that says it finished is a line of its own: {said}"
    );
    assert!(
        said.lines()
            .any(|line: &str| return line.starts_with("monochromatic-git-policy-cli: finished")),
        "and it begins its own line: {said}"
    );
    remove(root.as_path());
}

/// A copy that runs past the ceiling a command holds for work it did not start ends as a worktree named for removal,
/// names what ended it,
/// and is never staged again on every later command.
#[test]
fn a_copy_that_passes_its_ceiling_ends_named_and_is_not_staged_again() {
    let (root, repo, destination) = interrupted_add("owed-copy-ceiling");
    let common: PathBuf = repo.join(".git");
    let said: String = {
        let _shorter: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::ShorterCeilingForTheControl =
            crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::a_shorter_ceiling_for_this_thread(
                std::time::Duration::ZERO,
            );
        told_in(common.as_path(), destination.as_path())
    };
    assert!(
        !destination.join("cache/data").exists(),
        "it copied nothing: {said}"
    );
    assert!(
        unfilled_records_exist(common.as_path()).expect("records"),
        "the worktree is named as one whose files are missing: {said}"
    );
    assert!(
        said.contains("did not finish within the"),
        "the line says what ended it: {said}"
    );
    // The journal and the stage go with the copy that ended: a second command would stage the same tree again and stop at
    // the same ceiling, so what the copy had filled is removed rather than left for it.
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty(),
        "no journal outlives the copy that ended: {said}"
    );
    let stages: Vec<PathBuf> = std::fs::read_dir(root.as_path())
        .expect("the fixture root")
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path: &PathBuf| {
            return path.file_name().is_some_and(|name| {
                return name
                    .to_string_lossy()
                    .starts_with(".cli-git-worktree-copy-");
            });
        })
        .collect();
    assert!(
        stages.is_empty(),
        "no stage outlives the copy that ended: {stages:?}"
    );
    let again: String = told_in(common.as_path(), destination.as_path());
    assert!(
        again.contains("git worktree remove --force"),
        "every later command names what settles it: {again}"
    );
    assert!(
        !again.contains("finishing the ignored-state copy"),
        "and nothing stages the source again: {again}"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing is installed after the ceiling"
    );
    remove(root.as_path());
}

/// What:
/// An add killed after it bound its record and before its copy ran still names the copy it owes,
/// and the command run in that worktree makes it.
/// Why:
/// The binding is recorded the moment real Git returns,
/// which is before the copy runs,
/// so a record written with the binding alone named no source and no later command could ever make that copy;
/// the person was left with a worktree that looks ordinary,
/// holds less than its source ignores,
/// and a message that offered removing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claim.recordBinding(binding); expect(owedCopyOf(read(record))).toBeDefined(); toldIn(common, destination); expect(read(destination, 'cache/data')).toEqual('payload');
/// ```
#[test]
fn a_bound_record_keeps_the_copy_it_owes_until_the_worktree_makes_it() {
    let (root, repo, destination) = interrupted_add("owed-copy-bound");
    let common: PathBuf = repo.join(".git");
    let records: PathBuf = journal_root(common.as_path());
    let claim_path: PathBuf = claim_path_of(records.as_path());
    let record: PathBuf = claim_path.with_extension("add");
    let (container, _owner) = read_claim(claim_path.as_path())
        .expect("claim")
        .expect("named");
    let binding: Binding = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(
        common.as_path(),
        destination.as_path(),
    )
    .expect("bound")
    .binding;
    // The binding is recorded the moment Git returns, which is before the copy runs.
    let claim: StageClaim = StageClaim::adopted(
        claim_path.as_path(),
        container.as_path(),
        Some(record.as_path()),
    )
    .expect("adopted");
    claim.record_binding(&binding).expect("recorded");
    let text: String = std::fs::read_to_string(record.as_path()).expect("the record");
    assert!(
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::owed_copy_of(text.as_str()).is_some(),
        "the record written with the binding keeps the copy the add owes: {text}"
    );
    let said: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload",
        "the command in that worktree makes the copy: {said}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "and the records go: {said}"
    );
    remove(root.as_path());
}

/// What:
/// A record that names a copy is kept by a command that runs elsewhere,
/// and says which worktree makes it,
/// while the same record settles at once when it names no copy.
/// Why:
/// The record is the only place the copy's source and selection survive,
/// so a command that removes it leaves a worktree nothing can fill;
/// a record written by an earlier release names no source,
/// and nothing can fill that one,
/// so it is said once instead of on every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owed = reap(common); expect(owed[0]).toContain('is still owed'); expect(claimsExist(common)).toBe(true);
/// ```
#[test]
fn a_record_that_names_a_copy_is_kept_by_a_command_in_another_worktree() {
    let (root, repo, destination) = interrupted_add("owed-copy-kept");
    let common: PathBuf = repo.join(".git");
    let records: PathBuf = journal_root(common.as_path());
    let claim_path: PathBuf = claim_path_of(records.as_path());
    let record: PathBuf = claim_path.with_extension("add");
    let (container, _owner) = read_claim(claim_path.as_path())
        .expect("claim")
        .expect("named");
    let binding: Binding = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(
        common.as_path(),
        destination.as_path(),
    )
    .expect("bound")
    .binding;
    let claim: StageClaim = StageClaim::adopted(
        claim_path.as_path(),
        container.as_path(),
        Some(record.as_path()),
    )
    .expect("adopted");
    claim.record_binding(&binding).expect("recorded");
    let notices: Vec<String> =
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_stage_claim_reaping::reap_abandoned_stages(
            common.as_path(),
        )
        .expect("reap");
    assert!(
        notices.iter().any(|notice: &String| {
            return notice.contains("that copy is still owed")
                && notice.contains("the first command run in that worktree makes it");
        }),
        "{notices:?}"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the record that names the copy stays"
    );
    // Once the worktree's own command made the copy, nothing is owed and the records go.
    let said: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload",
        "{said}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "the records go with the copy: {said}"
    );
    remove(root.as_path());
}

/// A destination that holds the object the add's own snapshot became owes no copy,
/// and the directory Git made at the stage name goes with the add's records.
///
/// This is the kill point right after the exchange that publishes an add:
/// the record still names the copy the add owed,
/// so every command of the repository used to finish a copy nobody needed and to say the worktree was missing files it already held,
/// and the stage name held Git's own directory for ever (sonnet audit of alpha.10,
/// F6).
#[test]
fn a_destination_that_holds_the_adds_snapshot_owes_no_copy_and_leaves_no_stage() {
    let (root, repo, destination) = interrupted_add("owed-copy-snapshot-placed");
    let common: PathBuf = repo.join(".git");
    let claim_path: PathBuf = claim_path_of(
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root(common.as_path()).as_path(),
    );
    let (container, _owner): (PathBuf, Option<String>) = read_claim(claim_path.as_path())
        .expect("a claim that reads")
        .expect("one claim");
    let record: PathBuf = claim_path.with_extension("add");
    let owed: OwedCopy = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::owed_copy_of(
        std::fs::read_to_string(record.as_path())
            .expect("the record")
            .as_str(),
    )
    .expect("the record names the copy the add owed");
    let admin: PathBuf =
        registration_directory(destination.as_path()).expect("the worktree's registration");
    let placed = crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
        destination.as_path(),
    )
    .expect("the identity of the published snapshot");
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_made_object::record_made(
        common.as_path(),
        container.as_path(),
        placed,
    )
    .expect("the record of the snapshot");
    // The exchange put the snapshot at the destination and the directory Git made at the stage name, holding the pointer
    // Git wrote there.
    let pointer: Vec<u8> = std::fs::read(destination.join(".git")).expect("the pointer Git wrote");
    std::fs::create_dir_all(container.as_path()).expect("the directory Git made");
    std::fs::write(container.join(".git"), pointer.as_slice()).expect("Git's pointer");
    let git_made =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(container.as_path())
            .expect("the identity of the directory Git made");
    std::fs::write(
        record.as_path(),
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::registered_record_with(
            &Binding {
                destination: destination.clone(),
                destination_id: git_made,
                admin: admin.clone(),
                admin_id: crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
                    admin.as_path(),
                )
                .expect("the admin's identity"),
                pointer,
            },
            Some(&owed),
            None,
        )
        .as_bytes(),
    )
    .expect("the add's record");
    let said: String = told_in(common.as_path(), destination.as_path());
    assert!(
        !destination.join("cache/data").exists(),
        "nothing is copied into a worktree whose snapshot already holds the ignored files: {said}"
    );
    assert!(
        !said.contains("finishing the ignored-state copy"),
        "and no copy is started: {said}"
    );
    assert!(
        !said.contains("still owed"),
        "nothing is said to be owed: {said}"
    );
    assert!(
        !said.contains("may be missing"),
        "a snapshot that is in place is not missing the files its source ignores: {said}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "the add's records settle, because the snapshot is whole: {said}"
    );
    assert!(
        !container.exists(),
        "the directory Git made is removed with them: {said}"
    );
    remove(root.as_path());
}

/// What:
/// A worktree a copy already ended in is named,
/// and no command stages its source again.
/// Why:
/// A copy that ended ends the same way again:
/// the ceiling a command holds for work it did not start does not move,
/// and an entry the worktree holds with other bytes than the source's is still not replaced.
/// So the record the ending copy left is what every later command reads,
/// the claim that named the stage goes with the copy,
/// and one plain line says what ended it and what settles it by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rememberUnfilledWith({ claim, destination, identity, source, reason }); const said = toldIn(common, destination); expect(said).not.toContain('finishing the ignored-state copy'); expect(claimsExist(common)).toBe(false);
/// ```
#[test]
fn a_copy_that_ended_is_named_and_never_staged_again() {
    let (root, repo, destination) = interrupted_add("owed-copy-ended-skip");
    let common: PathBuf = repo.join(".git");
    let claim_path: PathBuf = claim_path_of(
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root(common.as_path()).as_path(),
    );
    let identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
            destination.as_path(),
        )
        .expect("identity");
    crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled_with(
        claim_path.as_path(),
        destination.as_path(),
        identity,
        repo.as_path(),
        None,
        "monochromatic-git-policy-cli: ignored-state copy would overwrite differing destination entry \"cache/data\".",
    )
    .expect("the record a copy that ended leaves");
    let said: String = told_in(common.as_path(), destination.as_path());
    assert!(
        !said.contains("finishing the ignored-state copy"),
        "nothing stages the source again: {said}"
    );
    assert!(
        said.contains("would overwrite differing destination entry"),
        "the line says what ended the copy: {said}"
    );
    assert!(
        said.contains("git worktree remove --force"),
        "and what settles the worktree by hand: {said}"
    );
    assert!(
        !destination.join("cache/data").exists(),
        "nothing was installed: {said}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "the claim goes with the copy it named: {said}"
    );
    // A later command says the one same thing and starts nothing either.
    let again: String = told_in(common.as_path(), destination.as_path());
    assert!(
        !again.contains("finishing the ignored-state copy"),
        "{again}"
    );
    assert!(
        again.contains("would overwrite differing destination entry"),
        "{again}"
    );
    remove(root.as_path());
}

/// What:
/// A stage a dead copy left is removed by the next command in the repository,
/// whichever worktree that command runs in,
/// and the worktree the copy was made for is named instead of staged again.
/// Why:
/// A stage holds the whole copy,
/// so a stage whose maker is gone is gigabytes nothing reads:
/// measured under `.claude/worktrees/` at 02:50 on 2026-11-30 as two folders of 5,674 and 5,670 MiB,
/// made at 20:29 and 20:30 the evening before (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "What was found").
/// A stage a living copy owns is never taken from under it,
/// which the controls of `worktree_copy_stage_claim` prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(claim.container); const said = toldIn(common, other); expect(exists(container)).toBe(false); expect(said).toContain('git worktree remove --force');
/// ```
#[test]
fn a_stage_a_dead_copy_left_is_removed_by_a_command_in_another_worktree() {
    let (root, repo, destination) = interrupted_add("owed-copy-dead-stage");
    let common: PathBuf = repo.join(".git");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "other", "../other"],
    );
    let other: PathBuf = std::fs::canonicalize(root.join("other")).expect("canonical other");
    let claim_path: PathBuf = claim_path_of(
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root(common.as_path()).as_path(),
    );
    let (container, _owner): (PathBuf, Option<String>) = read_claim(claim_path.as_path())
        .expect("a claim that reads")
        .expect("one claim");
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory(container.as_path())
        .expect("the stage the dead copy had filled");
    std::fs::write(container.join("payload-data"), b"what the copy had staged").expect("staged");
    let said: String = told_in(common.as_path(), other.as_path());
    assert!(
        !container.exists(),
        "the stage a dead copy left goes at the next command in the repository: {said}"
    );
    assert!(
        said.contains("the first command run in that worktree makes it"),
        "the worktree the copy was made for is named: {said}"
    );
    assert!(
        said.contains("removed the stage"),
        "and the stage it had filled is named as removed: {said}"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the claim and its record stay, so the worktree can make the copy: {said}"
    );
    assert!(
        !unfilled_records_exist(common.as_path()).expect("records"),
        "nothing was given up on: {said}"
    );
    // The worktree's own command makes the copy again from that record, and its records go with it.
    let again: String = told_in(common.as_path(), destination.as_path());
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("the ignored file arrived"),
        b"payload",
        "{again}"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "the records go with the copy: {again}"
    );
    remove(root.as_path());
}
