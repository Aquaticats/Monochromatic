//! What:
//!  Load the policy configuration of the worktree one invocation runs in,
//!  and render the events configuration loading can produce.
//! Why:
//!  Both wrapped Git commands and `git monochromatic-git-policy-cli check`/`fix` need the same answer:
//!      what does the `monochromatic-git-policy-cli.config.jsonc` of the worktree Git reported say.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const loaded = await loadIdentityConfig(location.identity);
//! ```

/// Import the sibling modules this lookup combines.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::rejected_settings::ConfigError;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::{
    LoadedConfig,
    ignored_legacy_notice,
    load_repository_config,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::CliGitConfig;
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    LEGACY_CONFIG_IGNORED_CODE,
    render_configuration_warning,
    render_engine_failure,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    WorktreeIdentity,
    worktree_root,
};
/// `PathBuf` is an owned filesystem path of raw OS bytes.
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// What:
///  Load the configuration for the worktree Git reported for this invocation.
///       `&WorktreeIdentity` borrows that answer;
///       `Result<LoadedConfig, ConfigError>` is the settings or the rejection.
/// Why:
///   The caller already asked Git where the command runs,
///  once,
///  so this function
///       starts no process.
///  Outside a worktree (no repository,
///  a bare repository,
///  the
///       inside of `.git`) there is no configuration file and the defaults apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function loadIdentityConfig(identity: WorktreeIdentity): Promise<LoadedConfig>;
/// ```
pub fn load_identity_config(identity: &WorktreeIdentity) -> Result<LoadedConfig, ConfigError> {
    // `let Some(root) = ... else { ... };` unwraps the worktree top level or exits.
    let Some(root) = worktree_root(identity) else {
        // `Ok(...)` is the success variant: no worktree means the defaults.
        return Ok(LoadedConfig {
            config: CliGitConfig::defaults(),
            // `None` records that no file was read.
            source: None,
            // `Vec::new()` is the empty owned list.
            ignored_legacy: Vec::<PathBuf>::new(),
            earlier_name_notice: None,
        });
    };
    let loaded: LoadedConfig = load_repository_config(root)?;
    // The one line about the settings file's name is said once per process, however many times the settings are loaded.
    if let Some(notice) = &loaded.earlier_name_notice
        && !EARLIER_NAME_SAID.swap(true, Ordering::Relaxed)
    {
        let _written = std::io::stderr().write_all(notice.as_bytes());
    }
    return Ok(loaded);
}

/// What:
///  Whether this process has already told the person about the settings file's name.
///  `AtomicBool` is a flag that threads share without a lock.
/// Why:
///   One invocation loads the settings more than once;
///  the owner decided on "one notice".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let earlierNameSaid = false;
/// ```
static EARLIER_NAME_SAID: AtomicBool = AtomicBool::new(false);

/// What:
///  Render the `config-invalid` event for a rejected configuration.
///       `String` is the owned,
///  line-terminated JSON line.
/// Why:
///   Configuration failures are machine-readable events with exit status 2,
///  on
///       standard error for wrapped commands and standard output for direct commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configInvalidEvent(error: ConfigError): string;
/// ```
pub fn config_invalid_event(error: &ConfigError) -> String {
    return render_engine_failure(0, EngineFailureCode::ConfigInvalid, error.message.as_str());
}

/// What:
///  Render one warning event per legacy file left beside the JSONC file.
/// Why:
///   The stale executable configuration is reported on every configuration load,
///       never ignored silently;
///  events are numbered from zero in file order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function legacyWarningEvents(loaded: LoadedConfig): string;
/// ```
pub fn legacy_warning_events(loaded: &LoadedConfig) -> String {
    // `String::new()` is empty owned text; `mut` allows appending.
    let mut events: String = String::new();
    // `if let Some(source) = &loaded.source` borrows the JSONC path when a file was read.
    if let Some(source) = &loaded.source {
        // `.iter().enumerate()` yields `(index, item)` pairs; `usize` is the index type.
        for (index, legacy) in loaded.ignored_legacy.iter().enumerate() {
            events.push_str(
                render_configuration_warning(
                    // `as u64` widens the index to the event number type.
                    index as u64,
                    LEGACY_CONFIG_IGNORED_CODE,
                    ignored_legacy_notice(legacy.as_path(), source.as_path()).as_str(),
                    // `.to_string_lossy()` renders the path as text, replacing undecodable bytes.
                    legacy.to_string_lossy().as_ref(),
                )
                .as_str(),
            );
        }
    }
    return events;
}

/// Disposable-repository controls stay out of the release executable.
#[cfg(test)]
#[path = "settings_of_the_worktree_a_command_runs_in_tests.rs"]
mod tests;
