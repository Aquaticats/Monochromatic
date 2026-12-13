//! A real Git reads the operand the end-of-options mark names rather than the option it looks like,
//! through the two builders the wrapper prints a command with.
//!
//! It stands beside the file that prints `git worktree remove --force <operand>`,
//! because the sentence the quotation proves is that file's own,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may not run a real Git
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::WORDS_CEILING;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

/// What:
///  `fn through_a_shell(printed)` runs one printed command text in a real shell,
///  with the same ceiling `words_of` gives its own shell.
/// Why:
///  The whitespace between the mark and the value is the shell's business,
///  so the control that proves Git reads the operand runs the text a person would paste.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const throughAShell = (printed: string) => bashOutput(['-c', printed]);
/// ```
fn through_a_shell(printed: &str) -> std::process::Output {
    let mut command: Command = Command::new("bash");
    command.arg("-c").arg(printed);
    return monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        WORDS_CEILING,
    )
    .expect("bash runs within the ceiling");
}

/// A worktree whose folder begins with a dash is read by Git as options without the mark,
/// and as the folder with it,
/// so the builder is the whole difference between the sentence and what the pasted line does.
///  The repository and the worktree are this control's own,
/// under a fixture it removes afterwards.
#[test]
fn real_git_reads_the_operand_the_mark_names_rather_than_the_option_it_looks_like() {
    let root: std::path::PathBuf = fixture("shell-quote-operand");
    let repository: std::path::PathBuf = root.join("real");
    git(root.as_path(), &["init", "--quiet", "real"]);
    git(
        repository.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message",
            "one",
            "--no-verify",
        ],
    );
    git(
        repository.as_path(),
        &["worktree", "add", "--quiet", "--detach", "--", "-rf"],
    );
    let folder: std::path::PathBuf = repository.join("-rf");
    assert!(
        folder.exists(),
        "the fixture worktree stands at {}",
        folder.display()
    );
    // What: the same sentence the crate prints before the mend, with the operand left bare.
    // Why:  this is the line whose reading the mark changes, and it must be read as options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bare = `cd ${shellQuote(repo)} && git worktree remove --force -rf`;
    // ```
    let bare: String = format!(
        "cd {} && git worktree remove --force -rf",
        shell_quote(repository.as_os_str().as_bytes())
    );
    let read_as_options = through_a_shell(bare.as_str());
    assert!(
        !read_as_options.status.success(),
        "bare, Git refuses the word as an option: {}",
        String::from_utf8_lossy(read_as_options.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(read_as_options.stderr.as_slice()).contains("unknown switch"),
        "bare, Git reads the word as an option: {}",
        String::from_utf8_lossy(read_as_options.stderr.as_slice())
    );
    assert!(folder.exists(), "the bare line removed nothing");
    // What: the sentence the crate prints after the mend, whose operand goes through the builder.
    // Why:  the worktree the sentence names is the one Git must remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = `cd ${shellQuote(repo)} && git worktree remove --force ${operandAfterTheEndOfOptions(Buffer.from('-rf'))}`;
    // ```
    let marked: String = format!(
        "cd {} && git worktree remove --force {}",
        shell_quote(repository.as_os_str().as_bytes()),
        operand_after_the_end_of_options(b"-rf")
    );
    let removed = through_a_shell(marked.as_str());
    assert!(
        removed.status.success(),
        "with the mark, Git removes the worktree: {}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(
        !folder.exists(),
        "the worktree the printed command named is gone"
    );
    remove(root.as_path());
}
