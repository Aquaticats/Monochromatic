//! What:
//!  Turns a plain forward of a push into a stacked push or a push that uploads Git LFS objects first,
//! and adds the warnings and reference-lock notices a forwarded command owes the caller.
//! Why:
//!  A push that may lose a race,
//! or that carries LFS objects,
//! must run as a child so the wrapper can explain a failure;
//!  every other forward stays a process replacement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stackIfPush(action, env): Action; needsLfsUpload(command, realGit, overlay): [boolean, string, settings?]
//! ```

use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::{
    parse_push_region,
    stackable_option_tokens,
};
/// What:
///  How a failed push is judged,
///  the two settings that judgement reads,
///  and the function that makes it.
/// Why:
///   The judgement is made once,
///  here,
///  where the words and the configuration are both in hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { heldJudgement, type ConfiguredPush, type HeldJudgement } from './command_push.ts';
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::{
    ConfiguredPush,
    HeldJudgement,
    held_judgement,
};
/// What:
///  A looked-up setting:
///  not set,
///  found,
///  or written in a way the reader does not handle.
/// Why:
///   An unreadable setting is taken as asking for submodules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Lookup<T> = 'unset' | { found: T } | 'unhandled';
/// ```
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::Lookup;
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::{
    ConfigSnapshot,
    read_config_snapshot,
};
/// Import the sibling modules the decision combines.
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::your_settings_for_this_wrapper::hooks_a_repository_configures::hooks_set_in_git_settings::external_hooks_warning;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    PushForward,
};
/// The upstream request the typed push carries and the branch reader it uses before the push runs.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_the_upstream_record::{
    current_branch_of,
    upstream_request,
};
/// The coordinator's Git for the branch read before the push runs.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::external_git_command::effective_directory;
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::after_the_directory_changes;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::{
    ResolvedCommand,
    resolve_forwarded_command,
};
/// The branches the push's discovery already read from its destination.
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_destination_confirms_tracking_refs::DestinationHeads;
/// Whether this repository asks for the upload at all.
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::uses_lfs;
use crate::uploading_large_files::reading_what_a_push_would_upload::settings_the_upload_plan_reads::settings_from_snapshot;
use crate::extra_working_folders_for_one_project::clearing_the_locks_before_a_fetch_or_push_goes_to_git::forwarded_lock_notice::{
    forwarded_lock_notice,
    is_covered,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::typed_push_that_lost_a_race::STACKED_PUSH_MARKER;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv and process.env, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Whether `command` is a push that must upload LFS objects first,
/// and the configuration warning for configured external hooks,
/// when the same read shows any,
/// as empty text otherwise.
///  A dry-run push reads the configuration too,
/// for the warning,
/// but uploads nothing.
/// Why:
///   A push that sends nothing (`--dry-run`) needs no upload,
/// and a repository without LFS keys needs none either.
///  One configuration read answers it,
/// made with the invocation's own global options;
/// when Git cannot list its configuration the hook is added anyway,
/// because it then decides with Git's own answers.
///  The warning costs no read of its own:
/// a push is the one forwarded command that already holds the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function needsLfsUpload(command, realGit, overlay): [boolean, string, settings, configured, snapshot];
/// ```
fn needs_lfs_upload(
    command: &ResolvedCommand,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> (
    bool,
    String,
    Option<Vec<(String, String)>>,
    ConfiguredPush,
    Option<ConfigSnapshot>,
) {
    if command.word() != b"push" {
        return (false, String::new(), None, ConfiguredPush::default(), None);
    }
    // A push region that does not parse is not known to be a dry run.
    let dry_run: bool = match parse_push_region(command.region(), &[]) {
        Ok(region) => region.dry_run,
        Err(_refused) => false,
    };
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: command.arguments[..command.subcommand_index].to_vec(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let snapshot: Option<ConfigSnapshot> = match start.path() {
        Some(directory) => read_config_snapshot(&context, directory),
        None => None,
    };
    let warning: String = external_hooks_warning(snapshot.as_ref()).unwrap_or_default();
    if dry_run {
        return (false, warning, None, ConfiguredPush::default(), None);
    }
    return match snapshot {
        Some(found) => {
            let uses: bool = uses_lfs(&found);
            // The settings are read only for a repository that uses LFS.
            let settings: Option<Vec<(String, String)>> = if uses {
                Some(settings_from_snapshot(&found))
            } else {
                None
            };
            let configured: ConfiguredPush = configured_push(&found);
            (uses, warning, settings, configured, Some(found))
        }
        // A configuration that cannot be read may ask for submodules.
        None => (
            true,
            warning,
            None,
            ConfiguredPush {
                asks_for_submodules: true,
                ..ConfiguredPush::default()
            },
            None,
        ),
    };
}

/// What:
///  Whether this configuration entry is `push.recurseSubmodules`.
///  `&&ConfigEntry` is a borrowed view of a borrowed entry,
///  which is what `find` hands its test.
/// Why:
///   Git writes the key in lower case when it lists its configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheSubmoduleSettingOfAPush = (entry) => entry.key === 'push.recursesubmodules';
/// ```
fn is_the_submodule_setting_of_a_push(
    entry: &&crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigEntry
) -> bool {
    return entry.key == "push.recursesubmodules";
}

/// What:
///  Whether this configuration entry is a `push.pushOption` that names words.
/// Why:
///   An empty value clears the list,
///  so it sends nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAPushOption = (entry) => entry.key === 'push.pushoption' && entry.value !== '';
/// ```
fn is_a_push_option(
    entry: &crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigEntry
) -> bool {
    return entry.key == "push.pushoption" && entry.value.as_deref().is_some_and(holds_words);
}

/// What:
///  Whether these bytes of a value are not empty.
///  `&[u8]` is a borrowed view of bytes.
/// Why:
///   A named function takes the place of a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsWords = (value: Uint8Array) => value.length > 0;
/// ```
fn holds_words(value: &[u8]) -> bool {
    return !value.is_empty();
}

/// What:
///  Read the settings of `ConfiguredPush` from one configuration reading.
/// Why:
///   `push.recurseSubmodules` decides when set,
///  and `submodule.recurse` stands in for it when it is not,
///  as Git reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configuredPush(snapshot: ConfigSnapshot): ConfiguredPush;
/// ```
fn configured_push(snapshot: &ConfigSnapshot) -> ConfiguredPush {
    // What: `.iter().rev().find(..)` walks the entries from the last to the first and keeps the first match.
    // Why:  Git's last value of a key wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = snapshot.entries.findLast((entry) => entry.key === 'push.recursesubmodules');
    // ```
    let own = snapshot
        .entries()
        .iter()
        .rev()
        .find(is_the_submodule_setting_of_a_push);
    let asks_for_submodules: bool = match own {
        // `match` picks by shape: the value's bytes, compared with the two spellings that ask for nothing.
        Some(entry) => !matches!(entry.value.as_deref(), Some(b"no" | b"false")),
        None => !matches!(
            snapshot.bool_value("submodule.recurse"),
            Lookup::Unset | Lookup::Found(false)
        ),
    };
    // `.any(..)` asks whether some entry passes the test.
    let sends_push_options: bool = snapshot.entries().iter().any(is_a_push_option);
    return ConfiguredPush {
        asks_for_submodules,
        sends_push_options,
        signs: !matches!(
            snapshot.bool_value("push.gpgsign"),
            Lookup::Unset | Lookup::Found(false)
        ),
        sets_up_upstream: matches!(
            snapshot.bool_value("push.autosetupremote"),
            Lookup::Found(true)
        ),
    };
}

/// What:
///  The directory the typed push's Git works in,
///  after its global options that change directory.
/// Why:
///  The push and the questions before it name the same repository through this directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workingDirectoryOf(start, globalPrefix): string | undefined
/// ```
fn working_directory_of(
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
    global_prefix: &[OsString],
) -> Option<PathBuf> {
    let directory = start.path()?;
    return Some(effective_directory(directory, global_prefix));
}

/// What:
///  Turn the forward of a plain push that may be integrated into a run that can integrate it,
///  and put the Git LFS upload in front of every push that publishes.
/// Why:
///   A push that lost a race to another session cannot succeed again,
/// and the wrapper can only look at its status
///  while it is alive;
///  the stacked push itself carries `STACKED_PUSH_MARKER`,
/// so it is forwarded as it is and never stacks again.
///   A real push in a repository with LFS keys also runs as a child that the Git LFS upload (`lfs_upload`) precedes,
///  the stacked push too,
/// so the parent can explain a failed upload;
///  the integration step's own dry-run queries never upload.
///   Every other action is returned unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stackIfPush(action: Action, environment, pushDestination?: DestinationHeads, start): Action;
/// ```
pub(crate) fn stack_if_push(
    action: Action,
    environment: &[(OsString, OsString)],
    push_destination: Option<DestinationHeads>,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    let (real_git, arguments, overlay, copy, outside_watch, stderr) = match action {
        Action::Forward {
            real_git,
            arguments,
            overlay,
            stderr,
        } => (real_git, arguments, overlay, None, None, stderr),
        Action::ForwardSettled {
            real_git,
            arguments,
            overlay,
            copy,
            origins: None,
            outside_watch,
            stderr,
        } => (real_git, arguments, overlay, copy, outside_watch, stderr),
        other => return other,
    };
    let context: GitContext = GitContext {
        real_git: real_git.clone(),
        overlay: overlay.clone(),
        global_prefix: Vec::new(),
        // These queries send no input, so no scratch directory is needed.
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let command: ResolvedCommand =
        resolve_forwarded_command(&context, environment, arguments.as_slice(), start.path());
    let (lfs, hook_warning, lfs_settings, configured, snapshot): (
        bool,
        String,
        Option<Vec<(String, String)>>,
        ConfiguredPush,
        Option<ConfigSnapshot>,
    ) = needs_lfs_upload(&command, real_git.as_path(), overlay.as_slice(), start);
    let stderr_with_warning: String = format!("{stderr}{hook_warning}");
    let stacked_already: bool = environment_value(environment, STACKED_PUSH_MARKER).is_some();
    let stack: bool = !stacked_already
        && command.word() == b"push"
        && stackable_option_tokens(command.region()).is_some();
    // A push that uploads LFS objects runs as a child like a stackable one: the parent that owns the push is the one
    // that explains a failed upload, and no wrapper is started for it.
    // What: the merge push of an integrated race is left to the run that integrates it.
    // Why:  That run reads the merge push's own status and makes another attempt from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = stackedAlready || command.word !== 'push' ? 'leftToGit' : heldJudgement(command.region, configured);
    // ```
    let held: HeldJudgement = if stacked_already || command.word() != b"push" {
        HeldJudgement::LeftToGit
    } else {
        held_judgement(command.region(), configured)
    };
    if stack || lfs || held != HeldJudgement::LeftToGit {
        // A push that neither stacks nor uploads was a plain forward, which judges a killed Git's locks first.
        let notice: String = if !stack && !lfs {
            forwarded_lock_notice(
                command.word(),
                &command.arguments[..command.subcommand_index],
                environment,
                &Judge::here(),
            )
        } else {
            String::new()
        };
        let global_prefix: &[OsString] = &command.arguments[..command.subcommand_index];
        let working_directory: Option<PathBuf> = working_directory_of(start, global_prefix);
        let starting: &Path = start.path().unwrap_or(Path::new("."));
        let repository_prefix: Vec<OsString> = after_the_directory_changes(starting, global_prefix);
        let current_branch: Option<String> = if configured.sets_up_upstream {
            match working_directory.as_ref() {
                Some(cwd) => {
                    let planning_git: PushGit = PushGit {
                        real_git: real_git.clone(),
                        cwd: cwd.clone(),
                        environment: environment_with_overlay(environment, overlay.as_slice()),
                        lfs: false,
                        global_prefix: repository_prefix.clone(),
                    };
                    current_branch_of(&planning_git)
                }
                None => None,
            }
        } else {
            None
        };
        let upstream = upstream_request(
            command.region(),
            configured,
            snapshot.as_ref(),
            current_branch.as_deref(),
        );
        return Action::ForwardPush {
            forward: Box::new(PushForward {
                real_git,
                subcommand_index: command.subcommand_index,
                arguments: command.arguments,
                overlay,
                copy,
                environment: environment.to_vec(),
                lfs,
                lfs_settings,
                lfs_destination: push_destination,
                stack,
                held,
                upstream,
                // A command the caller could not name a directory for keeps the ending it always had.
                start_directory: working_directory,
                repository_prefix,
            }),
            stderr: format!("{stderr_with_warning}{notice}"),
        };
    }
    // A plain forwarded fetch is relayed and retried, and a plain forwarded push becomes Git itself, so the reference locks of a killed Git are judged here, before.
    let lock_notice: String = if is_covered(command.word()) {
        forwarded_lock_notice(
            command.word(),
            &command.arguments[..command.subcommand_index],
            environment,
            &Judge::here(),
        )
    } else {
        String::new()
    };
    let stderr_with_locks: String = format!("{stderr_with_warning}{lock_notice}");
    let forwarded: Vec<OsString> = arguments;
    return match copy {
        Some(facts) => Action::ForwardSettled {
            real_git,
            arguments: forwarded,
            overlay,
            copy: Some(facts),
            origins: None,
            outside_watch,
            stderr: stderr_with_locks,
        },
        None => Action::Forward {
            real_git,
            arguments: forwarded,
            overlay,
            stderr: stderr_with_locks,
        },
    };
}
