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
use std::ffi::{
    OsStr,
    OsString,
};
use std::io::Write;
use std::path::Path;
#[cfg(unix)]
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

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
///  Run real Git in the typed worktree and answer its standard output without the final line ending.
/// Why:
///  Resolving a commit-ish or the worktree's branch needs the typed worktree's own Git answers,
///  and no answer means no command can be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = gitOutput(invocation, cwd, args);
/// ```
#[cfg(unix)]
fn git_output(
    invocation: &Invocation,
    cwd: &Path,
    arguments: &[OsString],
) -> Option<Vec<u8>> {
    let output = std::process::Command::new(&invocation.context.real_git)
        .current_dir(cwd)
        .args(arguments)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut bytes: Vec<u8> = output.stdout;
    while matches!(bytes.last().copied(), Some(b'\n' | b'\r')) {
        bytes.pop();
    }
    if bytes.is_empty() {
        return None;
    }
    return Some(bytes);
}

/// What:
///  Resolve one local commit-ish in the typed worktree to the commit it names.
/// Why:
///  HEAD-based and worktree-only names would otherwise resolve against the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = commitOf(invocation, linkedRoot, word);
/// ```
#[cfg(unix)]
fn commit_of(
    invocation: &Invocation,
    linked_root: &Path,
    word: &OsStr,
) -> Option<Vec<u8>> {
    let mut spec: Vec<u8> = word.as_encoded_bytes().to_vec();
    spec.extend_from_slice(b"^{commit}");
    return git_output(
        invocation,
        linked_root,
        &[
            OsString::from("rev-parse"),
            OsString::from("--verify"),
            OsString::from("--quiet"),
            OsString::from_vec(spec),
        ],
    );
}

/// What:
///  Whether a word is a branch,
///  tag,
///  remote or commit id that names the same commit everywhere.
/// Why:
///  Such words stay as written;
///  other names are resolved in the typed worktree before the command moves to the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = namesSameEverywhere(invocation, linkedRoot, word);
/// ```
#[cfg(unix)]
fn names_same_everywhere(
    invocation: &Invocation,
    linked_root: &Path,
    word: &[u8],
) -> bool {
    if word.len() >= 4
        && word.len() <= 64
        && word.iter().all(|byte| return byte.is_ascii_hexdigit())
    {
        return true;
    }
    if word.starts_with(b"refs/heads/")
        || word.starts_with(b"refs/tags/")
        || word.starts_with(b"refs/remotes/")
    {
        return true;
    }
    for prefix in ["refs/heads/", "refs/tags/", "refs/remotes/"] {
        let mut full: Vec<u8> = prefix.as_bytes().to_vec();
        full.extend_from_slice(word);
        let found = git_output(
            invocation,
            linked_root,
            &[
                OsString::from("rev-parse"),
                OsString::from("--verify"),
                OsString::from("--quiet"),
                OsString::from_vec(full),
            ],
        );
        if found.is_some() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a word names something only this worktree's Git state can resolve.
/// Why:
///  HEAD, @, -,
///  worktree-only pseudo refs and Git-folder files name different commits in the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const local = namesLinkedWorktreeOnly(invocation, identity, word);
/// ```
#[cfg(unix)]
fn names_only_this_worktree(
    invocation: &Invocation,
    linked_root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    word: &[u8],
) -> bool {
    if names_same_everywhere(invocation, linked_root, word) {
        return false;
    }
    if word == b"-"
        || word == b"@"
        || word.starts_with(b"@")
        || word == b"HEAD"
        || (word.starts_with(b"HEAD")
            && matches!(word.get(4).copied(), Some(b'^' | b'~' | b':' | b'@')))
        || word.starts_with(b"refs/worktree/")
        || word.starts_with(b"refs/bisect/")
    {
        return true;
    }
    if !word.contains(&b'/') && word.iter().any(|byte| return byte.is_ascii_uppercase()) {
        if word.iter().all(|byte| {
            return byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_';
        }) {
            return true;
        }
    }
    let relative = Path::new(OsStr::from_bytes(word));
    return !relative.is_absolute()
        && (git_dir.join(relative).exists() || common_dir.join(relative).exists());
}

/// What:
///  The branch the typed worktree is on,
///  or its commit when detached.
/// Why:
///  An add without a commit-ish starts at this worktree's HEAD,
///  which the main checkout does not share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = linkedHeadStart(invocation, linkedRoot);
/// ```
#[cfg(unix)]
fn linked_head_start(
    invocation: &Invocation,
    linked_root: &Path,
) -> Option<Vec<u8>> {
    if let Some(branch) = git_output(
        invocation,
        linked_root,
        &[
            OsString::from("symbolic-ref"),
            OsString::from("--short"),
            OsString::from("--quiet"),
            OsString::from("HEAD"),
        ],
    ) {
        return Some(branch);
    }
    return commit_of(invocation, linked_root, OsStr::new("HEAD"));
}

/// What:
///  The words after `add` for a command run from the main checkout that makes the same worktree.
///  `None` outside the command means the note is silent;
///  `Some(None)` means the note has only its sentence because no command means the same worktree.
/// Why:
///  The command must make the same commit and the same kind of branch as the typed add in the linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = linkedWorktreeCommandWhenMainServed(invocation, args, mainServed);
/// ```
#[cfg(unix)]
fn linked_worktree_command_when_main_served(
    invocation: &Invocation,
    arguments: &[OsString],
    main_served: bool,
) -> Option<Option<Vec<Vec<u8>>>> {
    if invocation.quiet || !invocation.creates || !main_served {
        return None;
    }
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        git_dir,
        worktree_root,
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
    let destination_at: usize = *parsed.operand_positions.first()?;
    let mut rewritten: Vec<Vec<u8>> = words
        .iter()
        .map(|word| return word.as_os_str().as_encoded_bytes().to_vec())
        .collect();
    rewritten[destination_at] = destination.as_os_str().as_encoded_bytes().to_vec();
    if let Some(target_at) = parsed.operand_positions.get(1).copied() {
        let word: &[u8] = words[target_at].as_os_str().as_encoded_bytes();
        if names_only_this_worktree(
            invocation,
            worktree_root.as_path(),
            git_dir.as_path(),
            common_dir.as_path(),
            word,
        ) {
            let Some(commit) = commit_of(
                invocation,
                worktree_root.as_path(),
                words[target_at].as_os_str(),
            ) else {
                return Some(None);
            };
            rewritten[target_at] = commit;
        }
        return Some(Some(rewritten));
    }
    let Some(start) = linked_head_start(invocation, worktree_root.as_path()) else {
        return Some(None);
    };
    if parsed.new_branch.is_none() && !parsed.detach {
        let Some(name) = destination.file_name() else {
            return Some(None);
        };
        let mut with_branch: Vec<Vec<u8>> = vec![b"-b".to_vec(), name.as_encoded_bytes().to_vec()];
        with_branch.extend(rewritten);
        with_branch.push(start);
        return Some(Some(with_branch));
    }
    rewritten.push(start);
    return Some(Some(rewritten));
}

/// What:
///  Build the linked-worktree note for a known answer of the main checkout's route gate.
/// Why:
///  The route gate reads the machine's pool and mount table;
///  keeping its answer an input lets controls prove the note's words and its silences without a pool.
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
    let command: Option<Vec<Vec<u8>>> =
        linked_worktree_command_when_main_served(invocation, arguments, main_served)?;
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        worktree_root,
        ..
    } = &invocation.identity
    else {
        return None;
    };
    let main_root: &Path = common_dir.parent()?;
    let quoted_linked: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(worktree_root.as_os_str().as_encoded_bytes());
    let quoted_main: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(main_root.as_os_str().as_encoded_bytes());
    let sentence: String = format!(
        "monochromatic-git-policy-cli: this add copies the ignored files of {quoted_linked} one by one; the same command for the main checkout clones in seconds with the main checkout's ignored files and build folders"
    );
    let Some(words) = command else {
        return Some(format!("{sentence}."));
    };
    let quoted_words: Vec<String> = words
        .iter()
        .map(|word| {
            return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(word);
        })
        .collect();
    return Some(format!(
        "{sentence}: `git -C {quoted_main} worktree add {}`",
        quoted_words.join(" ")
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
        linked_worktree_command_when_main_served,
        linked_worktree_note_when_main_served,
    };
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
    use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
        fixture,
        git,
        git_status,
    };
    use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
        AddRequest,
        read_add_request,
    };
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
    use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::{
        Path,
        PathBuf,
    };

    const FIXED_COMMIT: &str = "0000000000000000000000000000000000000000";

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
            OsString::from(FIXED_COMMIT),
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
            "git -C {} worktree add -b topic {} {FIXED_COMMIT}",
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

    fn repository(label: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
        let root: PathBuf = fixture(label);
        let main: PathBuf = root.join("main");
        std::fs::create_dir_all(main.as_path()).expect("main folder");
        git(
            main.as_path(),
            &["init", "--quiet", "--initial-branch=main"],
        );
        std::fs::write(main.join("one.txt"), "one").expect("first file");
        git(main.as_path(), &["add", "one.txt"]);
        git(
            main.as_path(),
            &["commit", "--quiet", "--message", "one", "--", "one.txt"],
        );
        let first: String = String::from_utf8_lossy(
            git(main.as_path(), &["rev-parse", "HEAD"])
                .stdout
                .as_slice(),
        )
        .trim()
        .to_string();
        git(main.as_path(), &["branch", "side-two", first.as_str()]);
        std::fs::write(main.join("two.txt"), "two").expect("second file");
        git(main.as_path(), &["add", "two.txt"]);
        git(
            main.as_path(),
            &["commit", "--quiet", "--message", "two", "--", "two.txt"],
        );
        let linked: PathBuf = main.join(".claude/worktrees/here");
        let linked_text: String = linked.to_str().expect("path text").to_string();
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "linked-branch",
                linked_text.as_str(),
                "HEAD",
            ],
        );
        std::fs::write(main.join("three.txt"), "three").expect("third file");
        git(main.as_path(), &["add", "three.txt"]);
        git(
            main.as_path(),
            &["commit", "--quiet", "--message", "three", "--", "three.txt"],
        );
        let destination: PathBuf = main.join(".claude/worktrees/next");
        return (root, main, linked, destination);
    }

    fn form_invocation(
        main: &Path,
        linked: &Path,
        destination: &Path,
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
                real_git: PathBuf::from(REAL_GIT),
                overlay: Vec::new(),
                global_prefix: Vec::new(),
                common_dir: Some(common_dir),
                step_record: CurrentStepRecord::nothing(),
            },
            add_plan: Some(AddPlan {
                destination: destination.to_path_buf(),
                insert_at: 4,
                quiet: false,
                target: None,
                checks_out_a_branch: true,
            }),
            quiet: false,
            #[cfg(target_os = "linux")]
            repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::default(),
        };
    }

    fn head_state(repository: &Path) -> (String, String) {
        let commit: String =
            String::from_utf8_lossy(git(repository, &["rev-parse", "HEAD"]).stdout.as_slice())
                .trim()
                .to_string();
        let symbolic = git_status(repository, &["symbolic-ref", "--short", "--quiet", "HEAD"]);
        let named: String = if symbolic.status.success() {
            String::from_utf8_lossy(symbolic.stdout.as_slice())
                .trim()
                .to_string()
        } else {
            String::from("detached")
        };
        return (commit, named);
    }

    #[test]
    fn the_suggested_command_makes_the_same_worktree_for_each_form() {
        for (label, words, keep_branch) in [
            ("with-branch", vec!["-b", "topic", "DEST"], false),
            ("plain", vec!["DEST"], false),
            ("head", vec!["DEST", "HEAD"], false),
            ("parent", vec!["DEST", "HEAD~1"], false),
            ("at", vec!["DEST", "@"], false),
            ("branch", vec!["DEST", "side-two"], true),
            ("detach", vec!["--detach", "DEST"], false),
        ] {
            let (root, main, linked, destination) = repository(label);
            let mut invocation: Invocation = form_invocation(&main, &linked, &destination);
            let destination_text: String = destination.to_str().expect("path text").to_string();
            let second: PathBuf = main.join(".claude/worktrees/next-two");
            let second_text: String = second.to_str().expect("path text").to_string();
            let mut typed_tail: Vec<OsString> = Vec::new();
            for word in &words {
                if *word == "DEST" {
                    typed_tail.push(OsString::from(destination_text.as_str()));
                } else {
                    typed_tail.push(OsString::from(*word));
                }
            }
            let mut arguments: Vec<OsString> = vec![
                OsString::from("-C"),
                linked.as_os_str().to_os_string(),
                OsString::from("worktree"),
                OsString::from("add"),
            ];
            arguments.extend(typed_tail.iter().cloned());
            let parsed = match read_add_request(typed_tail.as_slice()) {
                Some(AddRequest::Create(parsed)) => parsed,
                _ => panic!("fixture add is a creation"),
            };
            invocation.add_plan = Some(AddPlan {
                destination: destination.clone(),
                insert_at: 4,
                quiet: false,
                target: match parsed.operands.get(1) {
                    Some(word) => Some((*word).clone()),
                    None => None,
                },
                checks_out_a_branch: parsed.new_branch.is_none() && !parsed.detach,
            });
            let mut typed_args: Vec<&str> = vec!["worktree", "add"];
            for word in &words {
                if *word == "DEST" {
                    typed_args.push(destination_text.as_str());
                } else {
                    typed_args.push(*word);
                }
            }
            let typed = git_status(linked.as_path(), typed_args.as_slice());
            assert!(
                typed.status.success(),
                "typed add works for {label}: {}",
                String::from_utf8_lossy(typed.stderr.as_slice())
            );
            let typed_state = head_state(destination.as_path());
            let typed_branch: String = typed_state.1.clone();
            let note: String = linked_worktree_note_when_main_served(&invocation, &arguments, true)
                .expect("the note is written");
            let command: Vec<Vec<u8>> =
                linked_worktree_command_when_main_served(&invocation, &arguments, true)
                    .expect("the note is not silent")
                    .expect("the note can write a command");
            let mut command_words: Vec<OsString> =
                command.into_iter().map(OsString::from_vec).collect();
            let command_destination: usize = match read_add_request(command_words.as_slice()) {
                Some(AddRequest::Create(parsed)) => parsed.operand_positions[0],
                _ => panic!("the suggested command is a creation"),
            };
            command_words[command_destination] = OsString::from(second_text.as_str());
            git(
                main.as_path(),
                &["worktree", "remove", "--force", destination_text.as_str()],
            );
            if !keep_branch && typed_branch != "detached" {
                git(main.as_path(), &["branch", "-D", typed_branch.as_str()]);
            }
            let suggested_words: Vec<String> = std::iter::once(String::from("worktree"))
                .chain(std::iter::once(String::from("add")))
                .chain(
                    command_words
                        .iter()
                        .map(|word| return word.to_string_lossy().into_owned()),
                )
                .collect();
            let suggested_args: Vec<&str> =
                suggested_words.iter().map(String::as_str).collect();
            let suggested = git_status(main.as_path(), suggested_args.as_slice());
            assert!(
                suggested.status.success(),
                "suggested command works for {label}: {note}: {}",
                String::from_utf8_lossy(suggested.stderr.as_slice())
            );
            let suggested_state = head_state(second.as_path());
            assert_eq!(
                suggested_state, typed_state,
                "the suggested command makes the same commit and branch for {label}: {note}"
            );
            git(
                main.as_path(),
                &["worktree", "remove", "--force", second_text.as_str()],
            );
            remove(root.as_path());
        }
    }

    #[test]
    fn a_local_target_that_cannot_be_resolved_leaves_the_command_away() {
        let main: PathBuf = PathBuf::from("/virtual/main checkout");
        let linked: PathBuf = main.join(".claude/worktrees/here");
        let destination: PathBuf = main.join(".claude/worktrees/next");
        let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
        let arguments: Vec<OsString> = vec![
            OsString::from("-C"),
            linked.as_os_str().to_os_string(),
            OsString::from("worktree"),
            OsString::from("add"),
            destination.as_os_str().to_os_string(),
            OsString::from("HEAD"),
        ];
        let line: String = linked_worktree_note_when_main_served(&invocation, &arguments, true)
            .expect("the sentence is still written");
        assert!(line.ends_with("build folders."), "{line}");
        assert!(!line.contains("`git "), "{line}");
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
