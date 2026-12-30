//! What:
//!  The decision one wrapper invocation ends in.
//! Why:
//!  Forwarding replaces the process and cannot run inside a unit test;
//!  returning the decision as data lets every path be checked directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Action = { kind: 'forward'; ... } | { kind: 'exit'; code: number; stdout: string; stderr: string };
//! ```

/// `PathBuf` is an owned filesystem path of raw OS bytes.
/// What:
///  How a failed push is judged by what its destinations hold.
/// Why:
///   The plan of a push carries the judgement to the run that reads the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type HeldJudgement } from './command_push.ts';
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::HeldJudgement;

use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::CoordinatedForward;
/// What a command that only finishes hands back.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::Finished;
/// The branches a destination reported,
/// which the upload plan of the same push reads.
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_destination_confirms_tracking_refs::DestinationHeads;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
/// Why:
///   Environment additions are passed to Git without decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // [string, string][] environment pairs, but byte-preserving.
/// ```
use std::ffi::OsString;
use std::path::PathBuf;

/// What:
///  Exit code for a command a policy refused.
/// Why:
///   The wrapper's contract reserves 1 for a policy finding and 2 for a wrapper failure;
///  a command stopped at the last moment because its copy could not be made is a finding about that command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REJECTED_EXIT_CODE = 1;
/// ```
pub const REJECTED_EXIT_CODE: i32 = 1;

/// What:
///  What a plain push that may be integrated needs to run and,
/// when it fails on a divergence,
/// to merge.
/// Why:
///   The run keeps the caller's streams like the settled one does,
/// so the integration step starts from Git's status
///  and the same arguments,
/// environment and (inside a linked worktree) settlement as an unstacked push would have had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushForward = { realGit: string; args: string[]; overlay: [string, string][]; copy?: CopyFacts; subcommandIndex: number; environment: [string, string][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushForward {
    /// The selected real Git executable.
    pub real_git: PathBuf,
    /// The arguments Git receives,
    /// global options included.
    pub arguments: Vec<OsString>,
    /// Variables added to the inherited environment.
    pub overlay: Vec<(OsString, OsString)>,
    /// The linked-worktree settlement the run keeps when one applies.
    pub copy: Option<Box<CopyFacts>>,
    /// Index of `push` in `arguments`.
    pub subcommand_index: usize,
    /// The invocation's environment,
    /// which the integration step starts Git with.
    pub environment: Vec<(OsString, OsString)>,
    /// Whether this push must upload LFS objects first,
    /// by a `git-lfs push` the parent runs before the push.
    ///  Only the push itself is preceded by the upload;
    /// the integration step's dry-run queries are not.
    pub lfs: bool,
    /// The configuration entries the upload plan reads,
    /// from the snapshot taken when the invocation was planned.
    pub lfs_settings: Option<Vec<(String, String)>>,
    /// The branches the destination reported when this invocation discovered the push's updates,
    /// so the upload plan answers the tracking refs' question without a connection of its own.
    pub lfs_destination: Option<DestinationHeads>,
    /// Whether a push that fails on a divergence is integrated and pushed again.
    ///  A push that only needs the LFS upload explained keeps its own status.
    pub stack: bool,
    /// Whether a failed push ends well when its destinations hold everything it sends.
    pub(crate) held: HeldJudgement,
    /// What upstream settings the typed push asked Git to record for the branches it publishes.
    pub(crate) upstream: UpstreamRequest,
    /// The directory the typed push's Git works in,
    ///  read from the executable's entry after every `-C` of its global options,
    ///  and nothing when the caller could name none.
    ///  The questions,
    ///  the repeat and the merge start their Git children there.
    pub start_directory: Option<PathBuf>,
    /// The typed push's global options without their directory changes,
    ///  with `--git-dir` and `--work-tree` resolved once from the starting directory.
    ///  The questions and the merge name the same repository from the working directory.
    pub(crate) repository_prefix: Vec<OsString>,
}

/// What:
///  What the person's push asked of `branch.<name>.remote`,
///  `branch.<name>.merge` and `branch.<name>.rebase`.
/// Why:
///  `--set-upstream` applies to every branch the push publishes,
///  while `push.autoSetupRemote` applies only to the branch a bare push sends when it has no upstream yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UpstreamRequest = { explicit: boolean; autoBranch?: string; setupRebase: boolean };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct UpstreamRequest {
    /// Whether `--set-upstream` was enabled on the push.
    pub(crate) explicit: bool,
    /// The branch `push.autoSetupRemote` would set an upstream for,
    /// when the push leaves its refspec to Git and the branch has none.
    pub(crate) auto_branch: Option<String>,
    /// Whether `branch.autoSetupRebase` asks for `branch.<name>.rebase = true`.
    pub(crate) setup_rebase: bool,
}

impl UpstreamRequest {
    /// What:
    ///  Whether this push asked to record an upstream for the local branch `branch`.
    /// Why:
    ///  Only a published branch whose name this request covers receives the setting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request.appliesTo(branch)
    /// ```
    pub(crate) fn applies_to(
        &self,
        branch: &str,
    ) -> bool {
        return self.explicit || self.auto_branch.as_deref() == Some(branch);
    }
}

/// What:
///  What the executable must do for one invocation.
///       `Vec<OsString>` is an owned argument list;
///  `Vec<(OsString, OsString)>` is an owned list of name/value pairs;
///  `String` is owned UTF-8 text.
/// Why:
///   The executable performs exactly one of these:
///  become Git,
///  run Git and then add text,
///  or print and exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Action = { kind: 'forward'; realGit: string; args: string[]; overlay: [string, string][]; stderr: string }
///   | { kind: 'exit'; code: number; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    /// Become real Git.
    Forward {
        /// The selected real Git executable.
        real_git: PathBuf,
        /// The arguments Git receives:
        ///  no wrapper control,
        ///  fixed transforms applied.
        arguments: Vec<OsString>,
        /// Variables added to the inherited environment.
        overlay: Vec<(OsString, OsString)>,
        /// Complete warning event lines,
        ///  written to standard error before Git starts.
        stderr: String,
    },
    /// Forward an index writer under its landing lock:
    ///  coordinate,
    ///  run Git as a child,
    ///  release.
    ForwardCoordinated {
        /// What the coordinated run needs.
        forward: Box<CoordinatedForward>,
        /// Warning events written to standard error before the coordination starts.
        stderr: String,
    },
    /// Forward a command that the linked-worktree copy settles:
    ///  run Git as a child,
    ///  recover a copy a dead process left first,
    ///  copy ignored state when requested and retry older origins after successful worktree commands.
    ForwardSettled {
        /// The selected real Git executable.
        real_git: PathBuf,
        /// The arguments Git receives.
        arguments: Vec<OsString>,
        /// Variables added to the inherited environment.
        overlay: Vec<(OsString, OsString)>,
        /// What a copy or removal needs,
        /// if the command carries one.
        copy: Option<Box<CopyFacts>>,
        /// Common directory to check for older origins immediately before this command runs.
        origins: Option<PathBuf>,
        /// What stood outside the worktree where this command writes,
        ///  recorded before Git runs so the notice after it names only what Git overwrote.
        outside_watch: Option<
            Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>,
        >,
        /// Warning events written to standard error before Git starts.
        stderr: String,
    },
    /// A `git worktree remove` that no copy run carries:
    ///  run Git as a child,
    ///  then delete what it left of the folder where it ended the registration.
    ForwardRemoval {
        /// The selected real Git executable.
        real_git: PathBuf,
        /// The arguments Git receives.
        arguments: Vec<OsString>,
        /// Variables added to the inherited environment.
        overlay: Vec<(OsString, OsString)>,
        /// The repository's common Git directory.
        common_dir: PathBuf,
        /// The worktree the command removes.
        target: PathBuf,
        /// Warning events written to standard error before Git starts.
        stderr: String,
    },
    /// Forward a plain push as a child,
    /// so a push that lost a race to another session can be integrated:
    ///  run Git with the caller's streams,
    /// then merge in what landed on the remote and publish the merge.
    ForwardPush {
        /// What the run and the integration need.
        forward: Box<PushForward>,
        /// Warning events written to standard error before Git starts.
        stderr: String,
    },
    /// Run Git as a child for a top-level `--version`,
    /// `-v`,
    /// `--help` or `-h`,
    ///  and print the announcement on standard error after Git's own answer when Git exited with status 0.
    ForwardAnnounced {
        /// The selected real Git executable.
        real_git: PathBuf,
        /// The arguments Git receives.
        arguments: Vec<OsString>,
        /// Variables added to the inherited environment.
        overlay: Vec<(OsString, OsString)>,
        /// Complete text for standard error after Git's answer,
        ///  already line-terminated.
        announcement: String,
        /// Warning events written to standard error before Git starts.
        stderr: String,
    },
    /// Stop without running the caller's command.
    Exit {
        /// Process exit code.
        code: i32,
        /// Complete text for standard output,
        ///  already line-terminated.
        stdout: String,
        /// Complete text for standard error,
        ///  already line-terminated.
        stderr: String,
    },
    /// Stop without running the caller's command,
    /// with bytes on standard output and standard error.
    ///  `Vec<u8>` is a report exactly as it is written.
    /// Why:
    ///   A report that names pathnames cannot spell them as text:
    /// a pathname is a byte string,
    /// and its text spelling with replacement characters names a different file.
    /// The doctor's list of traditional hooks and the explanation of the Git LFS shims it found are such reports,
    /// and the second one goes to standard error beside the first.
    ExitBytes {
        /// Process exit code.
        code: i32,
        /// Complete report for standard output,
        ///  already line-terminated.
        stdout: Vec<u8>,
        /// Complete report for standard error,
        ///  already line-terminated.
        stderr: Vec<u8>,
    },
}

/// What:
///  Put a notice in front of the standard-error text an action already carries.
///       `Option<&str>` is the notice or nothing (`string | undefined`).
/// Why:
///   The notice that the real Git came from the unit's record and not from `PATH` is owed to the person
///  before anything else the invocation says,
///  whichever way the invocation ends;
///  every variant carries its standard-error text,
///  so the one prefix covers them all
///  and no start of Git has to know about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withLeadingNotice(action: Action, notice?: string): Action { return notice ? { ...action, stderr: notice + action.stderr } : action; }
/// ```
pub fn with_leading_notice(
    action: Action,
    notice: Option<&str>,
) -> Action {
    // `let Some(x) = ... else { return ...; }` returns the action unchanged when there is no notice.
    let Some(lead) = notice else {
        return action;
    };
    // `match` picks the variant and binds the fields it carries;
    //  `stderr: text` binds the field under a new name, `..` leaves the other fields as they are.
    match action {
        Action::Forward {
            real_git,
            arguments,
            overlay,
            stderr,
        } => {
            return Action::Forward {
                real_git,
                arguments,
                overlay,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::ForwardCoordinated {
            forward,
            stderr,
        } => {
            return Action::ForwardCoordinated {
                forward,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::ForwardSettled {
            real_git,
            arguments,
            overlay,
            copy,
            origins,
            outside_watch,
            stderr,
        } => {
            return Action::ForwardSettled {
                real_git,
                arguments,
                overlay,
                copy,
                origins,
                outside_watch,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::ForwardRemoval {
            real_git,
            arguments,
            overlay,
            common_dir,
            target,
            stderr,
        } => {
            return Action::ForwardRemoval {
                real_git,
                arguments,
                overlay,
                common_dir,
                target,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::ForwardPush {
            forward,
            stderr,
        } => {
            return Action::ForwardPush {
                forward,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::ForwardAnnounced {
            real_git,
            arguments,
            overlay,
            announcement,
            stderr,
        } => {
            return Action::ForwardAnnounced {
                real_git,
                arguments,
                overlay,
                announcement,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::Exit {
            code,
            stdout,
            stderr,
        } => {
            return Action::Exit {
                code,
                stdout,
                stderr: format!("{lead}{stderr}"),
            };
        }
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => {
            // The explanation's own bytes lead the report: a notice is text, and what follows it is not.
            let mut explained: Vec<u8> = lead.as_bytes().to_vec();
            explained.extend_from_slice(stderr.as_slice());
            return Action::ExitBytes {
                code,
                stdout,
                stderr: explained,
            };
        }
    }
}

/// What:
///  Turn what a command that only finishes hands back into the action the top level runs.
/// Why:
///   `what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::exit_report_written::write_exit` is the one place that writes a report,
///  so every command that only finishes reaches it through this one conversion,
///  and no caller of such a command builds an exit of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actionOfAFinishedCommand = (finished: Finished): Action => ({ kind: 'exitBytes', code: finished.code, stdout: finished.standardOutput, stderr: finished.standardError });
/// ```
pub(crate) fn action_of_a_finished_command(finished: Finished) -> Action {
    return Action::ExitBytes {
        code: finished.code,
        stdout: finished.standard_output,
        stderr: finished.standard_error,
    };
}

/// What:
///  Build the stop action for a wrapper failure described in prose,
///  after the lines a stage printed before it.
///       `printed_so_far` is the text already owed to standard error;
///  `&str` borrows the message;
///  the action owns its formatted copy.
/// Why:
///   These failures (no real Git,
///  a forwarding loop,
///  an unreadable repository) print one prefixed,
///  line-terminated diagnostic on standard error and exit 2,
///  and the policy stage may have printed a finding before the failure is known:
///  a person who turned a rule down to `warn` in order to be told reads that line too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureAfter(printedSoFar: string, message: string): Action;
/// ```
pub(crate) fn failure_after(
    printed_so_far: &str,
    message: &str,
) -> Action {
    return Action::Exit {
        code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
        // `String::new()` is empty owned text: nothing goes to standard output.
        stdout: String::new(),
        // `format!` builds the owned, line-terminated text.
        stderr: format!("{printed_so_far}monochromatic-git-policy-cli: {message}\n"),
    };
}

/// What:
///  Build the stop action for a wrapper failure described in prose.
///       `&str` borrows the message;
///  the action owns its formatted copy.
/// Why:
///   These failures (no real Git,
///  a forwarding loop,
///  an unreadable repository) print one prefixed,
///  line-terminated diagnostic on standard error and exit 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failure(message: string): Action;
/// ```
pub fn failure(message: &str) -> Action {
    return failure_after("", message);
}
