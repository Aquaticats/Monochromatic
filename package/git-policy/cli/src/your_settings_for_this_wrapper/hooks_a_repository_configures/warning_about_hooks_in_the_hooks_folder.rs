//! What:
//!  The non-blocking warning a wrapped commit prints when the configuration sets `core.hooksPath`.
//! Why:
//!  Traditional hooks (executable scripts in `.git/hooks` or in a `core.hooksPath` directory) are unsupported,
//! and
//!  their behavior with the wrapper is undefined.
//!  The commit path may not look for them:
//! a directory scan would cost file system calls on every commit.
//!  It already holds one free signal,
//! the configuration snapshot it read for other purposes,
//! so a configured
//!  `core.hooksPath` is the only trigger,
//! decided from memory alone.
//!  Finding the scripts themselves is the job of `git monochromatic-git-policy-cli doctor`.
//!  The line is a `configuration-warning` event,
//! which never blocks a command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const hooksPath = snapshot?.lastValue('core.hookspath');
//! if (hooksPath !== undefined && !isWrapperOwned(hooksPath)) stderr.write(renderConfigurationWarning(0, code, message, hooksPath));
//! ```

/// The configuration the commit read once.
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
/// Debug logging of a stream that refused the warning.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The line given to the stream on a thread of its own,
/// awaited no longer than that ceiling.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::write_within;
/// The answer whether a value of the key is one of the wrapper's own,
/// which the listing beside the warning reads.
use crate::waits_logs_names_and_checksums_used_everywhere::reading_the_pathnames_git_prints_and_the_hook_paths_it_configures::hooks_path_values::is_wrapper_hooks_path;
/// The warning's JSONL rendering,
/// shared with the other configuration warnings.
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::render_configuration_warning;
/// The longest this optional line may take to reach the stream it is written to.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WARNING_WRITE_CEILING;
/// A stream the warning is written to.
use std::io::Write;

/// Code of the configuration warning for a configured `core.hooksPath`.
pub const TRADITIONAL_HOOKS_UNSUPPORTED_CODE: &str = "traditional-hooks-unsupported";

/// Canonical (lowercase) snapshot key of the setting that triggers the warning.
const HOOKS_PATH_KEY: &str = "core.hookspath";

/// Module tag for diagnostics.
const TAG: &str = "traditionalHookWarning";

/// What:
///  The `core.hooksPath` value the user configured,
/// if the snapshot holds one.
/// Why:
///   The last entry of the key is the value Git uses;
/// a valueless or empty entry names no directory,
/// and the
///  wrapper's own overrides are not the user's,
/// so the last entry that is not one of them is the answer.
///  A command-scope entry the wrapper injected travels into a child Git,
/// so a commit run by such a child sees the
///  wrapper's value last and must still warn about the person's.
///  "The wrapper's own" is a value that reached Git as a `-c` option or through `GIT_CONFIG_PARAMETERS`
/// and names the
///  wrapper's own hooks-off directory (`is_wrapper_hooks_path`):
/// a file that merely spells that path is somebody's
///  choice and is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot.entries.filter(isHooksPath).reverse().find((e) => !isWrapperHooksPath(e.scope, e.value))?.value;
/// ```
pub fn configured_hooks_path(snapshot: &ConfigSnapshot) -> Option<String> {
    for candidate in snapshot.entries().iter().rev() {
        if candidate.key != HOOKS_PATH_KEY {
            continue;
        }
        // A valueless or empty entry is the person's own reset, and it names no directory.
        let bytes: &[u8] = candidate.value.as_deref()?;
        if bytes.is_empty() {
            return None;
        }
        let text: String = String::from_utf8_lossy(bytes).into_owned();
        // The wrapper's own entries sit last and are not the person's; what they override is.
        if is_wrapper_hooks_path(candidate.scope.as_str(), text.as_str()) {
            continue;
        }
        return Some(text);
    }
    return None;
}

/// What:
///  The warning line for a configured `core.hooksPath`,
/// or nothing when the snapshot sets none.
/// Why:
///   The answer comes from the snapshot alone,
/// so a repository without the setting pays no process start and no
///  file system call;
/// the directory is not looked at,
/// because `git monochromatic-git-policy-cli doctor` does that on request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hooksPath === undefined ? undefined : renderConfigurationWarning(0, code, message, hooksPath);
/// ```
pub fn traditional_hooks_warning(snapshot: Option<&ConfigSnapshot>) -> Option<String> {
    let value: String = configured_hooks_path(snapshot?)?;
    let message: String = format!(
        "`core.hooksPath` is set to {value}, so this repository may use traditional Git hooks (executable scripts in \
         a hooks directory). monochromatic-git-policy-cli supports no external hook program, traditional or configured: every Git it \
         starts has the hooks directory switched off, so these scripts never run. Express what a script checked as a \
         policy under policies in monochromatic-git-policy-cli.config.jsonc instead. \
         Run `git monochromatic-git-policy-cli doctor` to list the traditional hooks it can find."
    );
    return Some(render_configuration_warning(
        0,
        TRADITIONAL_HOOKS_UNSUPPORTED_CODE,
        message.as_str(),
        value.as_str(),
    ));
}

/// What:
///  Write the warning,
/// when there is one,
/// to `stream`.
/// Why:
///   The command's exit status already carries its result,
/// so a stream that refuses the line is logged and the
///  command goes on.
///  A stream whose reader has stopped draining waits in the kernel with no end,
/// and this line sits on
///  the commit's preparation path,
/// so the write runs on a thread of its own and the command waits for it no longer
///  than `WARNING_WRITE_CEILING`.
/// A line still waiting then is left behind and logged;
/// the commit goes on.
///  `bool` is whether the line reached the stream,
/// which a control reads and every caller may ignore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = traditionalHooksWarning(snapshot); if (line !== undefined) writeWithin(WARNING_WRITE_CEILING, stream, line);
/// ```
pub fn warn_traditional_hooks(
    snapshot: Option<&ConfigSnapshot>,
    stream: impl Write + Send + 'static,
) -> bool {
    let Some(line) = traditional_hooks_warning(snapshot) else {
        // A configuration with nothing to warn about lost nothing.
        return true;
    };
    let delivered: Option<std::io::Result<()>> = write_within(WARNING_WRITE_CEILING, stream, line);
    return match delivered {
        Some(Ok(())) => true,
        Some(Err(error)) => {
            debug(
                TAG,
                format!("the warning could not be written: {error}").as_str(),
            );
            false
        }
        None => {
            debug(
                TAG,
                format!("the warning was not written within {WARNING_WRITE_CEILING:?}").as_str(),
            );
            false
        }
    };
}

/// Warning controls stay out of the release executable.
#[cfg(test)]
#[path = "warning_about_hooks_in_the_hooks_folder_tests.rs"]
mod tests;
