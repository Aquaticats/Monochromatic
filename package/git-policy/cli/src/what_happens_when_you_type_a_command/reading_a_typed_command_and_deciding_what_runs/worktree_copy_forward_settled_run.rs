//! What:
//!  The settled run of one forwarded invocation:
//!  the copy's lifecycle with real Git as its runner
//!  and this process's standard error as its stream.
//! Why:
//!  Real Git runs as a child so the wrapper can copy the ignored state once it returns;
//!  no lock is held around it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGitWithWorktreeCopy({ args, gitPath, identity, command, environment });
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::{
    destination_is_the_routes_slot,
    the_routes_add,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    AddRequest,
    read_add_request,
};
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::{
    Invocation,
    exit_code,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::common_directory;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::query_directory;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_step_runner::ForwardedGit;
use crate::the_background_commit_helper::running_one_command_and_cleaning_up_the_worktree_it_made::worktree_copy_settles_one_invocation::run_with_worktree_copy;
/// Import the question of which source an add copies from.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registry::{
    observe_copy_source,
    read_registered_roots,
};
/// Import the choice of files a source hands over.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
/// Import the count of what a copy would take.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_amount::amount_a_copy_would_take;
/// Import the cause a plain add names.
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_plan::why_a_plain_add_by_its_words;
/// Import a byte count written in GiB or MiB.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::settling_clone_checks::size_in_words;
/// Import the quoting of a path in a line.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

/// What:
///  Say,
///  before Git runs,
///  that an add is not made as a clone,
///  why,
///  how much of the source's ignored state will be copied after it,
///  and which form is cloned.
///  `&mut impl Write` lends the place the line is written to.
///  Nothing is said for a quiet add,
///  an add the ladder serves,
///  a command that copies nothing
///  and a source whose ignored state is empty.
/// Why:
///   A plain add writes every ignored byte of the source anew.
///  On 2026-12-24 such an add wrote 55.8 GB in 20 minutes before the person ended it (issue 7292),
///  so the person hears the cause and the amount while nothing has been written yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayWhatAPlainAddCopies(invocation: Invocation, args: string[], stderr: Writable): void;
/// ```
#[cfg(unix)]
fn say_what_a_plain_add_copies(
    invocation: &Invocation,
    arguments: &[OsString],
    stderr: &mut impl Write,
) {
    if !invocation.creates || invocation.add_plan.is_some() || invocation.quiet {
        return;
    }
    // What: `is_none()` is true when no destination could be read.
    // Why: no copy is made for such an add, so there is nothing to announce.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (invocation.destination === undefined) return;
    // ```
    if invocation.destination.is_none() {
        return;
    }
    // What: `let Ok(Some(..)) = .. else { return; }` takes the observation out of "it worked and there is one".
    // Why: a failure here is said by the copy itself, which reads the same facts after Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observation = observeCopySource(identity, cwd); if (!observation) return;
    // ```
    let Ok(Some(observation)) =
        observe_copy_source(&invocation.identity, invocation.effective_cwd.as_path())
    else {
        return;
    };
    let Some(source) = observation.source_root.as_deref() else {
        return;
    };
    // What: the outer `match` takes the list of worktrees or its error, and the inner call counts.
    // Why: the count leaves nested worktrees out, as the copy does, and needs the list for that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counted = amountACopyWouldTake(context, source, readRegisteredRoots(context, observation), selection);
    // ```
    let counted = match read_registered_roots(&invocation.context, &observation) {
        Ok(roots) => amount_a_copy_would_take(
            &invocation.context,
            source,
            roots.as_slice(),
            &observation.selection,
        ),
        Err(error) => Err(error),
    };
    // What: `match` picks by the shape of the answer; `Ok(found) if ..` is an arm with a condition.
    // Why: a source with nothing ignored copies nothing, and a count that failed is said instead of hidden.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (counted.files === 0) return; const amount = `${size(counted.bytes)} (${counted.files} files and links)`;
    // ```
    let amount: String = match counted {
        Ok(found) if found.files == 0 => return,
        Ok(found) => format!(
            "{} ({} files and links)",
            size_in_words(found.bytes),
            found.files
        ),
        Err(error) => format!("an amount that could not be counted ({})", error.0),
    };
    let left_out: &str = match observation.selection {
        CopySelection::MainCheckout => "; nested checkouts, caches and run records are left out",
        _ => "",
    };
    let why: String = why_a_plain_add_by_its_words(arguments, invocation.destination.as_deref());
    // `let _written` drops the answer of the write: a closed standard error must not stop the add.
    let _written = writeln!(
        stderr,
        "monochromatic-git-policy-cli: this add is not made as a clone, {why}. Git makes it, and then {amount} of ignored files are copied from {} into the new worktree, builds included, because a new worktree is given what its source ignores{left_out}. An add that is cloned reads `git worktree add -b <new-branch> <path> <commit>`, without `--no-checkout` or `--orphan` and with no global option but -C.",
        quote(source.to_string_lossy().as_ref())
    );
}

/// What:
///  Tell the person who typed an add in a linked worktree that the same add for the main checkout clones,
///  and write the command that does so,
///  or answer nothing when the note would not be true.
/// Why:
///  An add typed in a linked worktree takes Git's own checkout and copies its ignored files one by one today,
///  while the same add typed for the main checkout is served by the ZFS clone route;
///  the note tells them before the copy starts,
///  with the destination made absolute so the written command means the same place from the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = linkedWorktreeAddNote(invocation, args);
/// ```
#[cfg(unix)]
fn linked_worktree_add_note(
    invocation: &Invocation,
    arguments: &[OsString],
) -> Option<String> {
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        ..
    } = &invocation.identity
    else {
        return None;
    };
    invocation.add_plan.as_ref()?;
    let destination = invocation.destination.as_deref()?;
    let main_root: &Path = common_dir.parent()?;
    let main_identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: common_dir.clone(),
        git_dir: common_dir.clone(),
        worktree_root: main_root.to_path_buf(),
    };
    let main_served: bool = matches!(
        the_routes_add(&main_identity, destination, &LiveMountedDatasets),
        Ok(Some(_))
    );
    return linked_worktree_note_when_main_served(invocation, arguments, main_served);
}

/// What:
///  Build the linked-worktree note for a known answer of the main checkout's route gate.
/// Why:
///  The route gate reads the machine's pool and mount table;
///  keeping its answer an input lets controls prove the note's words and its three silences without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = linkedWorktreeNoteWhenMainServed(invocation, args, mainServed);
/// ```
#[cfg(unix)]
fn linked_worktree_note_when_main_served(
    invocation: &Invocation,
    arguments: &[OsString],
    main_served: bool,
) -> Option<String> {
    if invocation.quiet || !invocation.creates || !main_served {
        return None;
    }
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        worktree_root,
        ..
    } = &invocation.identity
    else {
        return None;
    };
    let plan = invocation.add_plan.as_ref()?;
    let destination = invocation.destination.as_deref()?;
    let main_root: &Path = common_dir.parent()?;
    if !destination_is_the_routes_slot(main_root, destination) {
        return None;
    }
    let words: &[OsString] = arguments.get(plan.insert_at..)?;
    let Some(AddRequest::Create(parsed)) = read_add_request(words) else {
        return None;
    };
    let operand_at: usize = *parsed.operand_positions.first()?;
    let mut quoted_words: Vec<String> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let written: &[u8] = if at == operand_at {
            destination.as_os_str().as_encoded_bytes()
        } else {
            word.as_os_str().as_encoded_bytes()
        };
        quoted_words.push(
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(written),
        );
    }
    let quoted_linked: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(worktree_root.as_os_str().as_encoded_bytes());
    let quoted_main: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(main_root.as_os_str().as_encoded_bytes());
    let command: String = quoted_words.join(" ");
    return Some(format!(
        "monochromatic-git-policy-cli: this add copies the ignored files of {quoted_linked} one by one; the same command for the main checkout clones in seconds with the main checkout's ignored files and build folders: `git -C {quoted_main} worktree add {command}`"
    ));
}

/// What:
///  The settled run:
/// the lifecycle with real Git as its runner and the process's standard error as its stream.
/// Why:
///   Real Git runs as a child so the wrapper can copy the ignored state once it returns;
/// no lock is held around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGitWithWorktreeCopy({ args, gitPath, identity, command, environment });
/// ```
#[cfg(unix)]
pub(super) fn run_settled(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> ForwardedRun {
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        // Every copy query names absolute paths and leaves the caller's global options out.
        global_prefix: Vec::new(),
        // The copy queries send no input, so they need no scratch directory; the package repair that runs after the copy
        //  keeps the `Cargo.lock` bytes a clean displaces under the repository's Git directory, so the directory the
        //  identity names is handed on (`package_repair_cargo_lock.rs`).
        common_dir: common_directory(&facts.identity).map(Path::to_path_buf),
        step_record: CurrentStepRecord::nothing(),
    };
    let invocation: Invocation = Invocation {
        identity: facts.identity.clone(),
        effective_cwd: query_directory(&facts.identity),
        creates: facts.creates,
        destination: facts.destination.clone(),
        opted_out: false,
        short_circuit: false,
        context,
        add_plan: facts.add_plan.clone(),
        quiet: facts.quiet,
        #[cfg(target_os = "linux")]
        repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::from_arguments(arguments),
    };
    let mut stderr = std::io::stderr();
    if let Some(line) = linked_worktree_add_note(&invocation, arguments) {
        let _written = writeln!(stderr, "{line}");
    }
    say_what_a_plain_add_copies(&invocation, arguments, &mut stderr);
    // The runner starts Git as a child, so the wrapper is still there to copy once Git returns.
    let mut run_git: ForwardedGit<'_> = ForwardedGit {
        overlay,
        arguments,
        facts,
        invocation: &invocation,
        real_git,
        parallel: None,
        signalled: None,
    };
    match run_with_worktree_copy(&invocation, &mut run_git, &mut stderr) {
        Ok(settlement) => {
            if let Some(failure) = &settlement.copy_failure {
                // A closed standard error leaves nowhere to report the failure, and the exit status still carries it.
                let _ = writeln!(stderr, "{}", failure.0);
            }
            // What: A Git the person ran that was ended by a signal ends this process by that signal, unless the copy itself
            //       failed, whose message and status are the wrapper's own.
            // Why:  The plain forward replaces this process with Git, so a caller's `wait` sees `WIFSIGNALED` and a shell
            //       reports 128 + the signal; the copy route has to end the same way or a script that tells "the reader went
            //       away" from "Git failed" takes the wrong branch (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
            //       finding 3). A settled copy of a creating command keeps its own status, which is never a signal.
            if settlement.copy_failure.is_none()
                && settlement.git.code.is_none()
                && let Some(signal) = run_git.signalled
            {
                return ForwardedRun::Killed(signal);
            }
            // Git's own refusal of an occupied destination says only that the directory exists, and a person who removed the
            // worktree there was told what a removal had to leave. The line names each volume and what frees the path, so
            // "already exists" is answered by what stands there.
            if settlement.copy_failure.is_none()
                && settlement.git.code != Some(0)
                && let Some(destination) = facts.destination.as_ref()
            {
                let left: Vec<
                    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary,
                > = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::volumes_below(
                    destination.as_path(),
                );
                if !left.is_empty() {
                    let line: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::add_beside_a_volume_line(destination.as_path(), left.as_slice());
                    let _written = writeln!(stderr, "{line}");
                }
            }
            // A worktree Git just registered is recorded as one this program made, so a later merge that lands its branch
            // removes it by itself (`worktree_landed_removal.rs`). A record that cannot be written costs that one removal
            // and never the add.
            if facts.creates
                && settlement.copy_failure.is_none()
                && settlement.git.code == Some(0)
                && let (Some(destination), Some(common_dir)) = (
                    facts.destination.as_ref(),
                    common_directory(&facts.identity),
                )
            {
                crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record_or_log(
                    common_dir,
                    destination.as_path(),
                );
            }
            return ForwardedRun::Ran(exit_code(&settlement));
        }
        Err(failure) => {
            return ForwardedRun::Failed {
                stderr: format!("{}\n", failure.0),
                code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            };
        }
    }
}

#[cfg(all(test, unix))]
mod linked_worktree_note_tests {
    use super::{
        Invocation,
        linked_worktree_note_when_main_served,
    };
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
    use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
    use std::ffi::OsString;
    use std::path::{
        Path,
        PathBuf,
    };

    fn invocation_for(
        main: &Path,
        linked: &Path,
        destination: &Path,
        quiet: bool,
    ) -> Invocation {
        let common_dir: PathBuf = main.join(".git");
        return Invocation {
            identity: WorktreeIdentity::LinkedWorktree {
                common_dir: common_dir.clone(),
                git_dir: common_dir.join("worktrees/here"),
                worktree_root: linked.to_path_buf(),
            },
            effective_cwd: linked.to_path_buf(),
            creates: true,
            destination: Some(destination.to_path_buf()),
            opted_out: false,
            short_circuit: false,
            context: GitContext {
                real_git: PathBuf::from("/bin/false"),
                overlay: Vec::new(),
                global_prefix: Vec::new(),
                common_dir: Some(common_dir),
                step_record: CurrentStepRecord::nothing(),
            },
            add_plan: Some(AddPlan {
                destination: destination.to_path_buf(),
                insert_at: 4,
                quiet,
                target: Some(OsString::from("HEAD")),
                checks_out_a_branch: true,
            }),
            quiet,
            #[cfg(target_os = "linux")]
            repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::default(),
        };
    }

    fn arguments_for(
        linked: &Path,
        destination_word: &str,
    ) -> Vec<OsString> {
        return vec![
            OsString::from("-C"),
            linked.as_os_str().to_os_string(),
            OsString::from("worktree"),
            OsString::from("add"),
            OsString::from("-b"),
            OsString::from("topic"),
            OsString::from(destination_word),
            OsString::from("HEAD"),
        ];
    }

    #[test]
    fn a_relative_destination_becomes_the_real_destination_in_the_suggested_command() {
        let main: PathBuf = PathBuf::from("/virtual/main checkout");
        let linked: PathBuf = main.join(".claude/worktrees/here");
        let destination: PathBuf = main.join(".claude/worktrees/next");
        let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
        let arguments: Vec<OsString> = arguments_for(&linked, "../../.claude/worktrees/next");
        let rendered: Option<String> =
            linked_worktree_note_when_main_served(&invocation, &arguments, true);
        let line: String = rendered.expect("a served add writes the linked-worktree note");
        let expected: String = format!(
            "git -C {} worktree add -b topic {} HEAD",
            shell_quote(main.as_os_str().as_encoded_bytes()),
            shell_quote(destination.as_os_str().as_encoded_bytes()),
        );
        assert!(line.contains(expected.as_str()), "{line}");
        assert!(
            !line.contains("../../.claude/worktrees/next"),
            "a relative destination would name another place from the main checkout: {line}"
        );
        assert!(
            line.contains("copies the ignored files of"),
            "the note names the copy: {line}"
        );
    }

    #[test]
    fn a_path_with_a_space_is_quoted_in_the_note_and_its_command() {
        let main: PathBuf = PathBuf::from("/virtual/main checkout");
        let linked: PathBuf = main.join(".claude/worktrees/with space");
        let destination: PathBuf = main.join(".claude/worktrees/next topic");
        let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
        let arguments: Vec<OsString> = arguments_for(&linked, "../next topic");
        let line: String = linked_worktree_note_when_main_served(&invocation, &arguments, true)
            .expect("a served add writes the linked-worktree note");
        assert!(line.contains("'/virtual/main checkout'"), "{line}");
        assert!(
            line.contains("'/virtual/main checkout/.claude/worktrees/next topic'"),
            "{line}"
        );
        assert!(
            line.contains("'/virtual/main checkout/.claude/worktrees/with space'"),
            "{line}"
        );
    }

    #[test]
    fn the_note_is_silent_without_a_zfs_route() {
        let main: PathBuf = PathBuf::from("/virtual/main checkout");
        let linked: PathBuf = main.join(".claude/worktrees/here");
        let destination: PathBuf = main.join(".claude/worktrees/next");
        let arguments: Vec<OsString> = arguments_for(&linked, "../../.claude/worktrees/next");
        let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
        assert_eq!(
            linked_worktree_note_when_main_served(&invocation, &arguments, false),
            None,
            "no ZFS route on this computer"
        );
    }

    #[test]
    fn the_note_is_silent_for_a_destination_elsewhere() {
        let main: PathBuf = PathBuf::from("/virtual/main checkout");
        let linked: PathBuf = main.join(".claude/worktrees/here");
        let elsewhere: PathBuf = main.join("elsewhere/next");
        let arguments: Vec<OsString> = arguments_for(&linked, "../../elsewhere/next");
        let invocation: Invocation = invocation_for(&main, &linked, &elsewhere, false);
        assert_eq!(
            linked_worktree_note_when_main_served(&invocation, &arguments, true),
            None,
            "a destination elsewhere"
        );
    }

    #[test]
    fn the_note_is_silent_for_a_quiet_add() {
        let main: PathBuf = PathBuf::from("/virtual/main checkout");
        let linked: PathBuf = main.join(".claude/worktrees/here");
        let destination: PathBuf = main.join(".claude/worktrees/next");
        let arguments: Vec<OsString> = arguments_for(&linked, "../../.claude/worktrees/next");
        let invocation: Invocation = invocation_for(&main, &linked, &destination, true);
        assert_eq!(
            linked_worktree_note_when_main_served(&invocation, &arguments, true),
            None,
            "a quiet add"
        );
    }
}
