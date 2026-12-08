//! What:
//!  Turns a plain forward of a push into a stacked push or a push that uploads Git LFS objects first,
//! and adds the
//!  warnings and reference-lock notices a forwarded command owes the caller.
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

use crate::command::command_push::{
    parse_push_region,
    stackable_option_tokens,
};
use crate::config::config_snapshot::{
    ConfigSnapshot,
    read_config_snapshot,
};
/// Import the sibling modules the decision combines.
/// Where the landing a run serves writes the step it is inside.
use crate::foundation::current_step_record::CurrentStepRecord;
use crate::health::external_hooks::external_hooks_warning;
use crate::invocation::action::{
    Action,
    PushForward,
};
use crate::invocation::child_environment::environment_value;
use crate::invocation::forwarded_command::{
    ResolvedCommand,
    resolve_forwarded_command,
};
/// The branches the push's discovery already read from its destination.
use crate::lfs::lfs_destination_confirms_tracking_refs::DestinationHeads;
/// The two bounds the question is asked with:
/// the key prefixes LFS writes and the scopes every repository shares.
use crate::lfs::lfs_pre_push::{
    LFS_KEY_PREFIXES,
    MACHINE_SCOPES,
};
/// What:
///  Whether a configuration entry of this repository,
/// its worktree or the command line belongs to Git LFS.
/// Why:
///   `git lfs install` in an account writes `filter.lfs.*` to the global file,
/// which every repository then sees,
/// so a
///  global key says nothing about this repository.
///  The filter's first run in a repository writes `lfs.repositoryformatversion` to its local file,
/// and a server is
///  named by `lfs.url`;
/// one such key in the local,
/// worktree or command scope is the sign that pushed pointers need
///  their objects uploaded first,
/// without making every repository of the machine an LFS repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entries.some(({ scope, key }) => !['system', 'global'].includes(scope) && (key.startsWith('filter.lfs.') || key.startsWith('lfs.')));
/// ```
pub fn uses_lfs(snapshot: &ConfigSnapshot) -> bool {
    for entry in snapshot.entries() {
        if MACHINE_SCOPES.contains(&entry.scope.as_str()) {
            continue;
        }
        for prefix in LFS_KEY_PREFIXES {
            if entry.key.starts_with(prefix) {
                return true;
            }
        }
    }
    return false;
}
use crate::lfs::lfs_upload_settings::settings_from_snapshot;
use crate::lock::forwarded_lock_notice::{
    forwarded_lock_notice,
    is_covered,
};
use crate::lock::stale_ref_lock_judge::Judge;
use crate::push::push_stacking::STACKED_PUSH_MARKER;
use crate::transaction::transaction_git_request_and_reply_types::GitContext;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String`
///       must be UTF-8).
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv and process.env, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::Path;
/// What:
///  Whether `command` is a push that must upload LFS objects first,
/// and the configuration warning for configured
///  external hooks,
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
/// when Git cannot list its
///  configuration the hook is added anyway,
/// because it then decides with Git's own answers.
///  The warning costs no read of its own:
/// a push is the one forwarded command that already holds the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function needsLfsUpload(command, realGit, overlay): [boolean, string, settings];
/// ```
fn needs_lfs_upload(
    command: &ResolvedCommand,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    start: &crate::foundation::start_directory::StartDirectory,
) -> (bool, String, Option<Vec<(String, String)>>) {
    if command.word() != b"push" {
        return (false, String::new(), None);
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
        return (false, warning, None);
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
            (uses, warning, settings)
        }
        None => (true, warning, None),
    };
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
    start: &crate::foundation::start_directory::StartDirectory,
) -> Action {
    let (real_git, arguments, overlay, copy, stderr) = match action {
        Action::Forward {
            real_git,
            arguments,
            overlay,
            stderr,
        } => (real_git, arguments, overlay, None, stderr),
        Action::ForwardSettled {
            real_git,
            arguments,
            overlay,
            copy,
            stderr,
        } => (real_git, arguments, overlay, Some(copy), stderr),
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
    let (lfs, hook_warning, lfs_settings): (bool, String, Option<Vec<(String, String)>>) =
        needs_lfs_upload(&command, real_git.as_path(), overlay.as_slice(), start);
    let stderr_with_warning: String = format!("{stderr}{hook_warning}");
    let stacked_already: bool = environment_value(environment, STACKED_PUSH_MARKER).is_some();
    let stack: bool = !stacked_already
        && command.word() == b"push"
        && stackable_option_tokens(command.region()).is_some();
    // A push that uploads LFS objects runs as a child like a stackable one: the parent that owns the push is the one
    // that explains a failed upload, and no wrapper is started for it.
    if stack || lfs {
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
                // A command the caller could not name a directory for keeps the ending it always had.
                start_directory: start.path().map(Path::to_path_buf),
            }),
            stderr: stderr_with_warning,
        };
    }
    // A plain forwarded fetch or push becomes Git itself, so the reference locks of a killed Git are judged here, before.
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
            copy: facts,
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
