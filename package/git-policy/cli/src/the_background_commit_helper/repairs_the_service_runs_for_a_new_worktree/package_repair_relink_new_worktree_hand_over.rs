//! What:
//!  Hand one new worktree's packages to chromapm once,
//!  from either way an add finishes,
//!  and say the one line the person reads.
//! Why:
//!  Both adds used to carry the same hand-over and lines;
//!  one function keeps them from drifting,
//!  and a folder without `chromapm.plan.jsonc` is left alone,
//!  because chromapm refuses such a folder with status 2 and an install nothing can run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = handOverNewWorktreePackages({ realGit, commonDir, destination, source, quiet, notices });
//! ```

/// Import `Write`,
/// the trait an output stream implements through `write` and `write_fmt`.
/// What:
///  The writer this hand-over prints its one line to,
///  so an add's own notice stream or standard error receives it.
/// Why:
///  Both callers already own a writer for the person's lines,
///  and a control can hand a byte buffer instead of standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Node stream's write(chunk) or process.stderr.write.
/// ```
use std::io::Write;

/// Import `Path`,
/// the borrowed form of `PathBuf` that names a filesystem location.
/// What:
///  The borrowed folder path every field of the hand-over names.
/// Why:
///  The hand-over reads the folders and starts no ownership transfer,
///  so the callers keep their owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a plain string path.
/// ```
use std::path::Path;

/// Import the install hand-over,
/// which writes and wakes one record in the commit service's queue.
/// What:
///  `hand_over_install_to_the_service` carries a destination folder and the source it may borrow from into the queue.
/// Why:
///  The add hands the work to the service and returns;
///  this file decides only whether the folder is a chromapm folder and what line to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOverInstallToTheService } from './package_repair_relink';
/// ```
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::hand_over_install_to_the_service;

/// Import the environment reader the repair starts from.
/// What:
///  `the_environment_of_this_process` reads this process's search path and start directory for a repair.
/// Why:
///  The install record carries the add's search path so the service's own path cannot choose another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theEnvironmentOfThisProcess } from './package_repair_relink_job';
/// ```
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job::the_environment_of_this_process;

/// Import the three spellings of the add's search path in the record.
/// What:
///  `SearchPathOfTheAdd` is a tagged union of `NotRecorded`,
/// `Unset` and `Set`,
///  a sibling of an optional path that cannot tell an absent field from an unset path.
/// Why:
///  The record must say whether the add had no search path or the record predates the field;
///  the trio travels on to the service unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SearchPathOfTheAdd } from './package_repair_relink_record';
/// ```
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd;

/// Import the environment record a repair starts from.
/// What:
///  `RepairEnvironment` holds a search path and the bounds and start directory of one repair,
///  a sibling of a plain string path that would carry one fact alone.
/// Why:
///  `the_environment_of_this_process` answers this record,
///  and its two fields are what the record and the hand-over need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepairEnvironment } from 'monochromatic-fix-packages-after-copying-a-folder';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;

/// Import the wrapper command a person runs to repair packages by hand.
/// What:
///  `MANUAL_COMMAND` is the text of the command an add names when its hand-over fails.
/// Why:
///  The same command is named by the notice and by this line,
///  so one constant keeps both from drifting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MANUAL_COMMAND } from 'monochromatic-fix-packages-after-copying-a-folder';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::the_commands_a_repair_prints::MANUAL_COMMAND;

/// What:
///  The one file chromapm looks for in the folder itself to decide whether it has a plan.
/// Why:
///  `chromapm install --folder` refuses a folder without `chromapm.plan.jsonc` with status 2
///  (`package/chromapm/cli/src/toolchain/commands.rs:205`),
///  so the add asks the same question before it queues anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHROMAPM_PLAN_FILE_NAME = 'chromapm.plan.jsonc';
/// ```
const CHROMAPM_PLAN_FILE_NAME: &str = "chromapm.plan.jsonc";

/// What:
///  The three answers an add's package hand-over can leave.
/// Why:
///  Not every add is in a chromapm repository,
///  and the caller that prints the add's final sentence tells "nothing to do here" from "nothing was needed",
///  a sibling of a boolean pair that would not say why nothing was queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NewWorktreePackageAnswer = 'not-a-chromapm-folder' | 'queued' | 'needs-a-step';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NewWorktreePackageAnswer {
    /// The new folder holds no `chromapm.plan.jsonc`,
    /// so chromapm would refuse it and nothing was queued or printed.
    NotAChromapmFolder,
    /// A record for chromapm's install was queued and the service woken.
    Queued,
    /// The record could not be handed to the service;
    /// the line naming the reason and the manual command was printed.
    NeedsAStep,
}

/// What:
///  The folders,
///  the quiet flag and the writer one new worktree's package hand-over carries.
/// Why:
///  Both adds have the same five facts to give,
///  and one object keeps the call readable at both sites,
///  a sibling of a positional tuple whose long argument list held two paths in a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NewWorktreePackageHandOver = { realGit: string; commonDir: string; destination: string; source: string; quiet: boolean; notices: { write(text: string): void } };
/// ```
pub(crate) struct NewWorktreePackageHandOver<'a> {
    /// The real Git program the service route starts from.
    pub(crate) real_git: &'a Path,
    /// The repository's common Git directory,
    /// where the service's queue lives.
    pub(crate) common_dir: &'a Path,
    /// The new worktree whose packages chromapm installs.
    pub(crate) destination: &'a Path,
    /// The source checkout the new worktree may borrow its allowance from.
    pub(crate) source: &'a Path,
    /// Whether the person asked for no success lines.
    pub(crate) quiet: bool,
    /// The stream the person's line is written to.
    pub(crate) notices: &'a mut dyn Write,
}

/// What:
///  Queue chromapm's install for one new worktree and print the one line that says what became of it.
/// Why:
///  A folder with no chromapm plan would make chromapm answer status 2,
///  so this returns before queueing or printing;
///  a folder with a plan gets the record and the queued line,
///  or the line naming why the hand-over failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverNewWorktreePackages(h: NewWorktreePackageHandOver): NewWorktreePackageAnswer {
///   if (!isFile(join(h.destination, CHROMAPM_PLAN_FILE_NAME))) return 'not-a-chromapm-folder';
///   const env = theEnvironmentOfThisProcess();
///   const searchPath = env.searchPath === undefined ? { kind: 'unset' } : { kind: 'set', path: env.searchPath };
///   try {
///     const record = handOverInstallToTheService(h.realGit, h.commonDir, h.destination, h.source, searchPath, env.startDirectory);
///     if (!h.quiet) h.notices.write(`monochromatic-git-policy-cli: the package-manager state of ${h.destination} has work queued: ...`);
///     return 'queued';
///   } catch (reason) {
///     h.notices.write(`monochromatic-git-policy-cli: the worktree ${h.destination} still needs one step (...): ${reason}; run ${MANUAL_COMMAND}.`);
///     return 'needs-a-step';
///   }
/// }
/// ```
pub(crate) fn hand_over_new_worktree_packages(
    hand_over: NewWorktreePackageHandOver<'_>
) -> NewWorktreePackageAnswer {
    // What: the plan file's plain-file test, which is false for a missing file, a folder and a broken link.
    // Why:  chromapm's own `--folder` check stands on the same test (`commands.rs:205`),
    //       so the add skips exactly the folders chromapm refuses to install.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!handOver.destination.join(CHROMAPM_PLAN_FILE_NAME).isFile()) return 'not-a-chromapm-folder';
    // ```
    if !hand_over
        .destination
        .join(CHROMAPM_PLAN_FILE_NAME)
        .is_file()
    {
        // What: the answer that says nothing was queued, printed or repaired here.
        // Why:  the add's caller needs it to say nothing about packages in its final sentence.
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'not-a-chromapm-folder';
        // ```
        return NewWorktreePackageAnswer::NotAChromapmFolder;
    }
    // What: this process's search path and start directory, read through the repair's own environment reader.
    // Why:  the service is a resident process of another session, so the record carries the add's path.
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment: RepairEnvironment = the_environment_of_this_process();
    // ```
    let environment: RepairEnvironment = the_environment_of_this_process();
    // What: the search path as the record's three-way spelling: unset or the path the add held.
    // Why:  the record must tell an add with no path from a record written before the field existed.
    // In TS you'd write (pseudocode):
    // ```ts
    // const search_path: SearchPathOfTheAdd = environment.search_path === undefined ? { kind: 'unset' } : { kind: 'set', path: environment.search_path };
    // ```
    let search_path: SearchPathOfTheAdd = match environment.search_path.as_ref() {
        None => SearchPathOfTheAdd::Unset,
        Some(path) => SearchPathOfTheAdd::Set(path.clone()),
    };
    // What: the queue's record when the service took it, or the reason no service took the record.
    // Why:  both answers are the two lines the person can read about the package state.
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = handOverInstallToTheService(...);
    // ```
    let outcome: Result<
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::WrittenRecord,
        String,
    > = hand_over_install_to_the_service(
        hand_over.real_git,
        hand_over.common_dir,
        hand_over.destination,
        hand_over.source,
        search_path,
        &environment.start_directory,
    );
    return match outcome {
        Ok(record) => {
            if !hand_over.quiet {
                let _written: std::io::Result<()> = writeln!(
                    hand_over.notices,
                    "monochromatic-git-policy-cli: the package-manager state of {} has work queued: chromapm install will make it right after this command returns; its record {} shows its progress in {}/{{pending,claimed,done,failed}}.",
                    hand_over.destination.display(),
                    record.id,
                    record.work_dir.display()
                );
            }
            NewWorktreePackageAnswer::Queued
        }
        Err(reason) => {
            let _written: std::io::Result<()> = writeln!(
                hand_over.notices,
                "monochromatic-git-policy-cli: the worktree {} still needs one step (the package state was not handed to chromapm: {reason}); run {MANUAL_COMMAND}.",
                hand_over.destination.display()
            );
            NewWorktreePackageAnswer::NeedsAStep
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_new_worktree_hand_over_tests.rs"]
mod tests;
