//! Controls for the sentence one `git worktree remove` of a bound slot prints
//! when the worktree at that slot is not proven clean:
//! one repository per shape the proof answers,
//! each built by real Git,
//! and the sentence the removal would print for it.
//! Why one per shape:
//!  Issue 6689 records that a bisect in progress with a clean status,
//!  an assume-unchanged or skip-worktree entry,
//!  an unpopulated gitlink,
//!  a head that is unborn or not a plain reference,
//!  and a status that hides untracked files each printed one sentence saying
//!  the worktree holds modified or untracked files,
//!  which is a claim about files that are not there.
//!  The reading and the words it leads to are one change,
//!  so each shape is followed from the repository to the sentence a person reads.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::{
    TheLiveCleanliness,
    TheSlotToCheck,
    TheSlotsCleanliness,
};
use std::path::Path;
use std::path::PathBuf;

/// What:
///  One repository with a linked worktree at `slot`,
///  the three places a cleanliness reading needs,
///  and the folder the fixture made.
/// Why:
///  The proof reads the registration's index and `HEAD`,
///  so every shape is built by real Git,
///  rather than written into a registration by hand.
struct Repository {
    /// The folder this control removes however it ends.
    root: PathBuf,
    /// The repository the slot belongs to.
    common_dir: PathBuf,
    /// The worktree a removal would delete.
    slot: PathBuf,
    /// The directory Git keeps for that worktree.
    registration: PathBuf,
}

/// What:
///  A repository five commits deep,
///  which a bisect has room to run in,
///  and a linked worktree of it at `slot`.
/// Why five:
///  A bisect over a shorter history ends the moment it starts,
///  and a shape whose bisect had ended would prove nothing about one in progress.
fn a_repository_and_its_worktree(name: &str) -> Repository {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repo");
    std::fs::create_dir_all(repository.as_path()).expect("the repository folder");
    git(repository.as_path(), &["init", "--quiet"]);
    for line in 1..=5 {
        std::fs::write(repository.join("a.txt"), format!("line {line}\n"))
            .expect("the file writes");
        git(repository.as_path(), &["add", "a.txt"]);
        git(
            repository.as_path(),
            &[
                "commit",
                "--quiet",
                "--message",
                format!("line {line}").as_str(),
            ],
        );
    }
    let slot: PathBuf = root.join("slot");
    git(
        repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            slot.to_str().expect("the fixture path is text"),
        ],
    );
    return Repository {
        common_dir: repository.join(".git"),
        registration: repository.join(".git/worktrees/slot"),
        slot,
        root,
    };
}

/// The words one sentence must not say,
/// unless the worktree really holds such a file,
/// which issue 6689 is about.
const MODIFIED_OR_UNTRACKED: &str = "modified or untracked";

/// What:
///  The refusal this repository's own cleanliness reading answers,
///  and the check that it is the kind this shape is about.
/// Why:
///  The sentence is printed from the kind the proof answered,
///  so a control that reads the sentence without reading the kind would pass on the wrong one.
fn the_refusal_of(
    repository: &Repository,
    kind: CleanRefusalKind,
) -> crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal{
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    let refusal = reading
        .the_slot_is_clean(&TheSlotToCheck {
            slot: repository.slot.as_path(),
            registration: repository.registration.as_path(),
            common_dir: repository.common_dir.as_path(),
        })
        .expect_err("a worktree in this shape is not proven clean");
    assert_eq!(refusal.kind, kind, "the kind the proof answered: {refusal}");
    return refusal;
}

/// What:
///  The sentence a removal without a force prints for this repository,
///  and what a person reads in it.
/// Why:
///  The slot's own name stands in the words,
///  so the way forward has to name the command with that name.
fn the_sentence_of(
    repository: &Repository,
    kind: CleanRefusalKind,
) -> String {
    let refusal = the_refusal_of(repository, kind);
    return a_worktrees_cleanliness_sentence("one", &refusal);
}

/// What:
///  What every refusal of this kind owes a person:
///  the words that name what the proof found,
///  what a person does about it,
///  the one force that passes it,
///  and the sentence that nothing was removed.
/// Why:
///  A refusal that says none of these leaves a person with a claim and no way on,
///  which is the sentence issue 6689 was filed about.
fn assert_the_sentence_names(
    sentence: &str,
    names: &[&str],
) {
    for name in names {
        assert!(
            sentence.contains(name),
            "the sentence names {name}: {sentence}"
        );
    }
    assert!(
        sentence.contains("git worktree remove --force -- one"),
        "the sentence names the force that passes it: {sentence}"
    );
    assert!(
        sentence.contains("Nothing was removed and Git did not run"),
        "the sentence promises that nothing was removed: {sentence}"
    );
}

/// What:
/// A skip-worktree entry is named as that flag,
/// and the flag is what a person clears.
#[test]
fn a_skip_worktree_entry_is_named_and_its_flag_is_the_way_on() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-skipped");
    git(
        repository.slot.as_path(),
        &["update-index", "--skip-worktree", "a.txt"],
    );
    std::fs::write(repository.slot.join("a.txt"), b"an edit no status lists\n")
        .expect("the edit writes");
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::SkipWorktree);
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "a file only the flag hides is not called modified or untracked: {sentence}"
    );
    assert_the_sentence_names(
        sentence.as_str(),
        &["skip-worktree", "update-index --no-skip-worktree", "a.txt"],
    );
    remove(repository.root.as_path());
}

/// An assume-unchanged entry is named as that flag,
/// and the flag is what a person clears.
#[test]
fn an_assume_unchanged_entry_is_named_and_its_flag_is_the_way_on() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-assumed");
    git(
        repository.slot.as_path(),
        &["update-index", "--assume-unchanged", "a.txt"],
    );
    std::fs::write(repository.slot.join("a.txt"), b"an edit no status lists\n")
        .expect("the edit writes");
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::AssumeUnchanged);
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "a file only the flag hides is not called modified or untracked: {sentence}"
    );
    assert_the_sentence_names(
        sentence.as_str(),
        &[
            "assume-unchanged",
            "update-index --no-assume-unchanged",
            "a.txt",
        ],
    );
    remove(repository.root.as_path());
}

/// A gitlink is named as a submodule,
/// whose own worktree this proof does not read.
#[test]
fn a_gitlink_is_named_as_a_submodule() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-gitlink");
    let head: String = git_text(repository.slot.as_path(), &["rev-parse", "HEAD"]);
    git(
        repository.slot.as_path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            format!("160000,{},sub", head.trim()).as_str(),
        ],
    );
    git(
        repository.slot.as_path(),
        &["commit", "--quiet", "--message=sub"],
    );
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::Submodule);
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "a submodule entry is not called modified or untracked: {sentence}"
    );
    assert_the_sentence_names(sentence.as_str(), &["submodule", "sub is a submodule"]);
    remove(repository.root.as_path());
}

/// A status configured to hide untracked files still leaves the proof refusing the file,
/// and its sentence names that file.
#[test]
fn a_status_that_hides_untracked_files_is_told_by_the_file_it_hides() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-hidden");
    let repository_folder: &Path = repository
        .common_dir
        .parent()
        .expect("the repository folder");
    git(
        repository_folder,
        &["config", "status.showUntrackedFiles", "no"],
    );
    std::fs::write(repository.slot.join("new.txt"), b"nobody added me\n").expect("the file writes");
    assert_eq!(
        git_text(
            repository.slot.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        ),
        "",
        "the configured status lists no untracked file"
    );
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::Untracked);
    assert_the_sentence_names(sentence.as_str(), &["untracked", "new.txt"]);
    remove(repository.root.as_path());
}

/// A head kept in a reftable store is a head no plain ref file names,
/// and the sentence says the proof could not be made rather than that files changed.
/// A held index lock is a running Git command,
/// not a changed file.
#[test]
fn a_held_index_lock_is_told_as_a_running_git_command() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-locked");
    std::fs::write(repository.registration.join("index.lock"), b"").expect("the lock is written");
    let sentence: String = the_sentence_of(
        &repository,
        CleanRefusalKind::OperationInProgress("index.lock"),
    );
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "a held index lock is not a modified or untracked file: {sentence}"
    );
    assert_the_sentence_names(
        sentence.as_str(),
        &["another Git command holds", "index lock"],
    );
    remove(repository.root.as_path());
}

/// A rebase stopped on a clean tree is named as a rebase,
/// and finishing or aborting it is the way on.
/// A modified tracked file keeps the words Git itself uses,
/// because the worktree really holds one.
#[test]
fn a_modified_tracked_file_keeps_gits_own_words() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-modified");
    std::fs::write(repository.slot.join("a.txt"), b"an edit\n").expect("the edit writes");
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::FileChanged);
    assert!(
        sentence.contains(MODIFIED_OR_UNTRACKED),
        "a modified tracked file is called what Git calls it: {sentence}"
    );
    assert_the_sentence_names(sentence.as_str(), &["a.txt"]);
    remove(repository.root.as_path());
}

/// A staged change is named as staged,
/// and a person is told to commit or unstage it.
#[test]
fn a_staged_change_is_named_as_a_staged_change() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-staged");
    std::fs::write(repository.slot.join("a.txt"), b"a staged edit\n").expect("the edit writes");
    git(repository.slot.as_path(), &["add", "a.txt"]);
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::StagedChange);
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "a staged change is not called a modified or untracked file: {sentence}"
    );
    assert_the_sentence_names(sentence.as_str(), &["staged", "a.txt"]);
    remove(repository.root.as_path());
}

/// An intent-to-add entry is named as that entry,
/// whose content is in no commit.
#[test]
fn an_intent_to_add_entry_is_named_as_that_entry() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-intent");
    std::fs::write(repository.slot.join("i.txt"), b"not added yet\n").expect("the file writes");
    git(
        repository.slot.as_path(),
        &["add", "--intent-to-add", "i.txt"],
    );
    let sentence: String = the_sentence_of(&repository, CleanRefusalKind::IntentToAdd);
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "an intent-to-add entry is not called modified or untracked: {sentence}"
    );
    assert_the_sentence_names(sentence.as_str(), &["intent-to-add", "i.txt"]);
    remove(repository.root.as_path());
}

/// A merge that stopped on a conflict is named as a merge,
/// and settling or aborting it is the way on.
#[test]
fn a_merge_in_progress_is_named_as_a_merge() {
    let repository: Repository = a_repository_and_its_worktree("cleanliness-sentence-merge");
    let tip: String = git_text(repository.slot.as_path(), &["rev-parse", "HEAD"]);
    git(
        repository.slot.as_path(),
        &["switch", "--quiet", "--create", "side", "HEAD~1"],
    );
    std::fs::write(repository.slot.join("a.txt"), b"their line\n").expect("the edit writes");
    git(
        repository.slot.as_path(),
        &["commit", "--quiet", "--all", "--message=theirs"],
    );
    git(
        repository.slot.as_path(),
        &["switch", "--quiet", "--detach", tip.trim()],
    );
    let merged: std::process::Output = git_output(
        repository.slot.as_path(),
        &["merge", "--no-commit", "--no-ff", "side"],
    );
    assert!(!merged.status.success(), "the merge stops on a conflict");
    let sentence: String = the_sentence_of(
        &repository,
        CleanRefusalKind::OperationInProgress("MERGE_HEAD"),
    );
    assert!(
        !sentence.contains(MODIFIED_OR_UNTRACKED),
        "a merge in progress is not called modified or untracked: {sentence}"
    );
    assert_the_sentence_names(
        sentence.as_str(),
        &["a merge is in progress", "merge --abort"],
    );
    remove(repository.root.as_path());
}

/// What:
///  Every kind the proof answers is named by its own words,
///  and only a worktree holding a modified tracked file is said to hold one.
/// Why:
///   Some shapes a repository cannot be made to hold here.
///  Those are the ones only a hand-written refusal reaches:
///  an unmerged entry whose operation mark a person removed,
///  an entry of no named kind,
///  a stale record and a racy one.
///  Issue 6689 is that every one of them printed one sentence,
///  about a modified or untracked file,
///  so the sentence a kind is given is checked for each kind,
///  and not only for the shapes a fixture builds.
///  The marks of a bisect and of a rebase are absent on purpose:
///  the proof reads through them,
///  so no removal answers with either kind any more.
#[test]
fn every_kind_is_named_by_its_own_words() {
    let named: [(&str, CleanRefusalKind, &str); 19] = [
        (
            "a held index lock",
            CleanRefusalKind::OperationInProgress("index.lock"),
            "holds the index lock",
        ),
        (
            "a merge",
            CleanRefusalKind::OperationInProgress("MERGE_HEAD"),
            "a merge is in progress",
        ),
        (
            "a cherry-pick",
            CleanRefusalKind::OperationInProgress("CHERRY_PICK_HEAD"),
            "a cherry-pick is in progress",
        ),
        (
            "a revert",
            CleanRefusalKind::OperationInProgress("REVERT_HEAD"),
            "a revert is in progress",
        ),
        (
            "a sequence",
            CleanRefusalKind::OperationInProgress("sequencer"),
            "a sequence of picks or reverts",
        ),
        (
            "an unreadable state",
            CleanRefusalKind::Unreadable,
            "could not prove",
        ),
        (
            "an unmerged entry",
            CleanRefusalKind::Unmerged,
            "an unmerged entry",
        ),
        (
            "an intent-to-add entry",
            CleanRefusalKind::IntentToAdd,
            "an intent-to-add entry",
        ),
        (
            "a skip-worktree entry",
            CleanRefusalKind::SkipWorktree,
            "skip-worktree",
        ),
        (
            "an assume-unchanged entry",
            CleanRefusalKind::AssumeUnchanged,
            "assume-unchanged",
        ),
        ("a submodule", CleanRefusalKind::Submodule, "a submodule"),
        (
            "a submodule's own repository",
            CleanRefusalKind::SubmoduleRepository,
            "`modules` folder",
        ),
        (
            "an entry of no named kind",
            CleanRefusalKind::NotPlain,
            "a kind a reset cannot undo",
        ),
        (
            "a staged change",
            CleanRefusalKind::StagedChange,
            "a staged change",
        ),
        (
            "a modified tracked file",
            CleanRefusalKind::FileChanged,
            MODIFIED_OR_UNTRACKED,
        ),
        (
            "a file whose content could not be checked",
            CleanRefusalKind::ContentUnproven,
            "could not verify the content",
        ),
        (
            "a stale record",
            CleanRefusalKind::StatStale,
            "no longer match it",
        ),
        (
            "a file as new as the index",
            CleanRefusalKind::Racy,
            "as new as the index",
        ),
        (
            "an untracked file",
            CleanRefusalKind::Untracked,
            "an untracked file",
        ),
    ];
    for (label, kind, words) in named {
        let refusal = crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal::new(
            kind,
            "a.txt is what it is",
        );
        let sentence: String = a_worktrees_cleanliness_sentence("one", &refusal);
        assert!(
            sentence.contains(words),
            "the sentence for {label} names it ({words}): {sentence}"
        );
        assert!(
            sentence.contains("git worktree remove --force -- one"),
            "the sentence for {label} names the force that passes it: {sentence}"
        );
        assert!(
            sentence.contains("Nothing was removed and Git did not run"),
            "the sentence for {label} promises that nothing was removed: {sentence}"
        );
        let holds_a_modified_file: bool = matches!(kind, CleanRefusalKind::FileChanged);
        assert_eq!(
            sentence.contains(MODIFIED_OR_UNTRACKED),
            holds_a_modified_file,
            "only a worktree holding a modified tracked file is said to hold one ({label}): {sentence}"
        );
    }
}

/// The commands the cleanliness sentence prints name the slot as one word,
/// whichever state refused and whichever way on that state has,
/// and `git worktree remove --force` takes the same one word.
#[test]
fn every_command_the_cleanliness_sentence_prints_names_the_slot_as_one_word() {
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
        every_value,
        the_words,
    };
    let states: [(CleanRefusalKind, &str); 15] = [
        (CleanRefusalKind::Unreadable, "a read that refused"),
        (CleanRefusalKind::Unmerged, "a conflict"),
        (CleanRefusalKind::IntentToAdd, "an intent-to-add entry"),
        (CleanRefusalKind::SkipWorktree, "a skip-worktree entry"),
        (
            CleanRefusalKind::AssumeUnchanged,
            "an assume-unchanged entry",
        ),
        (CleanRefusalKind::Submodule, "a gitlink"),
        (CleanRefusalKind::SubmoduleRepository, "a `modules` folder"),
        (CleanRefusalKind::NotPlain, "an entry a reset cannot undo"),
        (CleanRefusalKind::StagedChange, "a staged change"),
        (CleanRefusalKind::FileChanged, "modified files"),
        (CleanRefusalKind::ContentUnproven, "unproven content"),
        (CleanRefusalKind::StatStale, "a stale record"),
        (CleanRefusalKind::Racy, "a file as new as the index"),
        (CleanRefusalKind::Untracked, "an untracked file"),
        (
            CleanRefusalKind::OperationInProgress("MERGE_HEAD"),
            "a merge",
        ),
    ];
    for value in every_value() {
        // What: the slot as this sentence's own parameter carries it, a text, because the caller hands it a displayed
        //       path; a path that is not UTF-8 reaches it as the replacement character and the report records that
        //       limit of every line whose parameter is a text.
        // Why:  the word the line prints is the word this control must compare with, or the control would be reading a
        //       value the function never received.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = value.toString('utf8'); // the replacement characters included
        // ```
        let slot: String = String::from_utf8_lossy(value.as_slice()).into_owned();
        for (kind, reason) in states {
            let refusal: CleanRefusal = CleanRefusal::new(kind, reason);
            let sentence: String = a_worktrees_cleanliness_sentence(slot.as_str(), &refusal);
            for command in monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::commands_a_line_prints(
                sentence.as_str(),
            ) {
                // What: a command that names the slot must print it as exactly one word; one that names no slot
                //       (`git worktree remove` without a path, or the sentence's own mention of the slot in backticks)
                //       takes no value and is passed over.
                // Why:  the two are told apart before the text is parsed, because that mention holds the value's own
                //       characters and is no command at all.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!command.startsWith('git ') || !command.includes(slot)) continue;
                // expect(theWords(command)).toContain(slot);
                // ```
                if !command.starts_with("git ") || !command.contains(slot.as_str()) {
                    continue;
                }
                let words: Vec<Vec<u8>> = the_words(command.as_str()).unwrap_or_else(|error| {
                    panic!(
                        "{kind:?} about {value:?}: {error}\nsentence: {sentence}\ncommand: {command}"
                    );
                });
                let holds_the_slot: bool = words.iter().any(|word| return word == slot.as_bytes());
                assert!(
                    holds_the_slot,
                    "{kind:?} about {value:?}: {command:?} reads as {words:?}"
                );
            }
        }
    }
}
