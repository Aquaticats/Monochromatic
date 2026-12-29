//! Controls for the operand part of a printed command:
//! one mended sentence of each program this round touched,
//! driven with the awkward values the crate's commands are tried with and with `-rf`,
//! `--force` and `-`,
//! each command read out of the line the sentence printed and parsed as a shell reads it.
//! Why:
//!  A sentence that prints the mark and the value through different places can still print one of them wrong,
//!  so the control takes the command from the printed line rather than composing a command of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const value of awkwardValues()) expectWords(commandOf(line, 'rm --recursive'), ['rm', '--recursive', '--', value]);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::{
    A_MOUNT_POINT,
    Boundary,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    every_value,
    expect_words,
    path_of,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{
    a_submodule_repository_left_in_the_registration_report,
    registration_volume_report,
    unwalkable_registration_report,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::an_unmounted_clones_sentence;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence;

/// What:
///  `fn awkward_values()` is every value the crate's printed commands are tried with,
///  and then the three words a program reads as an option rather than as a name:
///  a worktree folder named `-rf`,
///  a branch or a slot named `--force`,
///  and the one byte `-`.
/// Why:
///  The first list is the crate's own (`HOSTILE_VALUES` and `HOSTILE_BYTES`),
///  and the last three are the words this round's mend exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const awkwardValues = () => [...everyValue(), Buffer.from('-rf'), Buffer.from('--force'), Buffer.from('-')];
/// ```
fn awkward_values() -> Vec<Vec<u8>> {
    // What: a list of values, each the bytes of one name a person may type.
    // Why:  the crate's own values come first and this round's three after them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values: Buffer[] = [...everyValue()];
    // ```
    let mut values: Vec<Vec<u8>> = every_value();
    for word in ["-rf", "--force", "-"] {
        values.push(word.as_bytes().to_vec());
    }
    return values;
}

/// What:
///  `fn the_words(parts, value)` is the words a control expects:
///  the command's own words and then the value as one word.
/// Why:
///  One assertion says the program,
///  its options,
///  the mark and the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (parts: Buffer[], value: Buffer): Buffer[] => [...parts, value];
/// ```
fn the_words(
    parts: &[&[u8]],
    value: &[u8],
) -> Vec<Vec<u8>> {
    // What: the list a control compares the parsed words with.
    // Why:  the command's words are written once and the value is appended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected: Buffer[] = [];
    // ```
    let mut expected: Vec<Vec<u8>> = Vec::new();
    for part in parts {
        expected.push(part.to_vec());
    }
    expected.push(value.to_vec());
    return expected;
}

/// A stopped removal can be reversed without handing the shell part of the slot as a command.
#[test]
fn the_unmounted_slot_can_be_inspected_before_any_forced_removal() {
    for value in awkward_values() {
        let slot: &str = std::str::from_utf8(value.as_slice()).unwrap_or("a slot that is no text");
        let line: String = an_unmounted_clones_sentence(slot);
        let cancel = "git monochromatic-git-policy-cli cancel-worktree-removal";
        let command = command_of(line.as_str(), cancel);
        expect_words(
            command.as_str(),
            the_words(
                &[
                    b"git",
                    b"monochromatic-git-policy-cli",
                    b"cancel-worktree-removal",
                    b"--",
                ],
                slot.as_bytes(),
            )
            .as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the cancellation for {value:?}: {error}");
        });
        assert!(line.contains("original checkout"), "{line}");
        assert!(
            line.find(cancel) < line.find("git worktree remove --force"),
            "{line}"
        );
    }
}

/// The forced removal a bound slot's refusal prints names the slot after the mark,
/// for every awkward value and for the three words a program reads as an option.
#[test]
fn a_forced_removal_reads_the_mark_and_then_the_slot() {
    for value in awkward_values() {
        let slot: &str = std::str::from_utf8(value.as_slice()).unwrap_or("a slot that is no text");
        let line: String = an_unmounted_clones_sentence(slot);
        let command: String = command_of(line.as_str(), "git worktree remove --force");
        expect_words(
            command.as_str(),
            the_words(
                &[b"git", b"worktree", b"remove", b"--force", b"--"],
                slot.as_bytes(),
            )
            .as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the forced removal of {value:?}: {error}");
        });
    }
}

/// The cleanliness sentence's forced removal names the slot after the mark,
/// and its `git -C` commands take the slot as the option's own value.
#[test]
fn a_cleanliness_sentence_reads_the_slot_as_the_value_of_the_option_it_follows() {
    let refusal: CleanRefusal = CleanRefusal::new(
        CleanRefusalKind::Unreadable,
        "the proof could not read the index",
    );
    for value in awkward_values() {
        let slot: &str = std::str::from_utf8(value.as_slice()).unwrap_or("a slot that is no text");
        let line: String = a_worktrees_cleanliness_sentence(slot, &refusal);
        let command: String = command_of(line.as_str(), "git worktree remove --force");
        expect_words(
            command.as_str(),
            the_words(
                &[b"git", b"worktree", b"remove", b"--force", b"--"],
                slot.as_bytes(),
            )
            .as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the cleanliness sentence's forced removal of {value:?}: {error}");
        });
        // What: the `git -C` command of the same sentence, whose value needs no mark.
        // Why:  Git reads the word after `-C` as the folder whatever it begins with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expectWords(commandOf(line, 'git -C'), ['git', '-C', value, 'status']);
        // ```
        let status: String = command_of(line.as_str(), "git -C");
        expect_words(
            status.as_str(),
            vec![
                b"git".to_vec(),
                b"-C".to_vec(),
                slot.as_bytes().to_vec(),
                b"status".to_vec(),
            ]
            .as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the cleanliness sentence's `git -C` about {value:?}: {error}");
        });
    }
}

/// The registration-volume report's two commands name the path after the mark,
/// for `umount` and for `btrfs subvolume delete`.
#[test]
fn an_unmount_and_a_subvolume_delete_read_the_mark_and_then_the_path() {
    for value in awkward_values() {
        let root: std::path::PathBuf = path_of(value.as_slice());
        let target: std::path::PathBuf = root.join("wt");
        let admin: std::path::PathBuf = root.join("admin");
        let found: Boundary = Boundary {
            path: root.clone(),
            what: A_MOUNT_POINT,
        };
        let report: String = registration_volume_report(target.as_path(), admin.as_path(), &found);
        expect_words(
            command_of(report.as_str(), "umount").as_str(),
            the_words(&[b"umount", b"--"], value.as_slice()).as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the unmount of {value:?}: {error}");
        });
        expect_words(
            command_of(report.as_str(), "btrfs subvolume delete").as_str(),
            the_words(
                &[b"btrfs", b"subvolume", b"delete", b"--"],
                value.as_slice(),
            )
            .as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the subvolume delete of {value:?}: {error}");
        });
    }
}

/// The submodule reports' `rm` and `chmod` name the folder after the mark.
#[test]
fn a_recursive_removal_and_a_recursive_mode_change_read_the_mark_and_then_the_folder() {
    for value in awkward_values() {
        let folder: std::path::PathBuf = path_of(value.as_slice());
        let left: String = a_submodule_repository_left_in_the_registration_report(
            folder.as_path(),
            folder.as_path(),
            folder.as_path(),
        );
        expect_words(
            command_of(left.as_str(), "rm --recursive").as_str(),
            the_words(&[b"rm", b"--recursive", b"--"], value.as_slice()).as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the recursive removal of {value:?}: {error}");
        });
        let unreadable: String = unwalkable_registration_report(
            folder.as_path(),
            folder.as_path(),
            "the registration could not be read",
        );
        expect_words(
            command_of(unreadable.as_str(), "chmod --recursive").as_str(),
            the_words(
                &[b"chmod", b"--recursive", b"u+rwx", b"--"],
                value.as_slice(),
            )
            .as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the recursive mode change of {value:?}: {error}");
        });
    }
}
