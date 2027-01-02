//! What:
//!     Reads the `utmctl` command,
//!     its call bound and this computer's UTM data folder from the environment.
//! Why:
//!     A malformed value is handed over before the Mac is asked,
//!     and the key folder clean-up needs the same data folder today's program uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/config.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each UTM command reads its settings and data folder from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the owned path type for this computer's UTM keys folder.
/// What:
///     `PathBuf` owns a filesystem path.
///     Its sibling `Path` borrows one.
/// Why:
///     Machine key folders are joined under the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's settings readers trim each variable the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON command parser the host SSH settings already use.
/// What:
///     `parse_json_command` reads a JSON array of non-empty strings.
///     Its sibling `command_from_variable` adds a default executable for an unset variable.
/// Why:
///     `MVM_UTMCTL_COMMAND` is either empty for the default program or that JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseToolCommand } from './libvirt-tools-configuration.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::parse_json_command;

/// Environment variable naming the `utmctl` program on the Mac,
/// copied from `UTMCTL_COMMAND_ENV` in `package/mvm/cli/src/backend/utm/config.ts:24`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTMCTL_COMMAND_ENV = 'MVM_UTMCTL_COMMAND';
/// ```
const UTMCTL_COMMAND_ENV: &str = "MVM_UTMCTL_COMMAND";

/// Environment variable naming the milliseconds one `utmctl` call may take,
/// copied from `UTMCTL_TIMEOUT_ENV` in `package/mvm/cli/src/backend/utm/config.ts:29`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTMCTL_TIMEOUT_ENV = 'MVM_UTMCTL_TIMEOUT_MS';
/// ```
const UTMCTL_TIMEOUT_ENV: &str = "MVM_UTMCTL_TIMEOUT_MS";

/// Environment variable moving this computer's UTM data folder,
/// copied from `UTM_DATA_DIR_ENV` in `package/mvm/cli/src/backend/utm/config.ts:34`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTM_DATA_DIR_ENV = 'MVM_UTM_DATA_DIR';
/// ```
const UTM_DATA_DIR_ENV: &str = "MVM_UTM_DATA_DIR";

/// Where `utmctl` stands on the Mac when no variable names another program,
/// copied from `DEFAULT_UTMCTL_COMMAND` in `package/mvm/cli/src/backend/utm/config.ts:45`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_UTMCTL_COMMAND = '/opt/homebrew/bin/utmctl';
/// ```
const DEFAULT_UTMCTL_COMMAND: &str = "/opt/homebrew/bin/utmctl";

/// Longest one `utmctl` call may take by default,
/// copied from `DEFAULT_UTMCTL_TIMEOUT_MS` in `package/mvm/cli/src/backend/utm/config.ts:54`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_UTMCTL_TIMEOUT_MS = 30_000;
/// ```
const DEFAULT_UTMCTL_TIMEOUT_MS: u64 = 30_000;

/// One call's UTM settings.
/// What:
///     `UtmSettings` holds the `utmctl` words,
///     call timeout and this computer's data folder.
///     Its sibling is today's separate reader functions in `config.ts`.
/// Why:
///     Every `utmctl` call,
///     key folder removal and orphan sweep reads these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UtmSettings = { command: string[]; timeoutMs: number; dataDir: string };
/// ```
pub(crate) struct UtmSettings {
    /// Executable and leading words that run `utmctl` on the Mac.
    pub(crate) command: Vec<String>,
    /// Milliseconds one `utmctl` call may take.
    pub(crate) timeout_ms: u64,
    /// Folder on this computer holding UTM keys.
    pub(crate) data_dir: PathBuf,
}

/// Read one complete UTM settings set,
/// or nothing when a variable is malformed.
/// What:
///     `pub(crate) fn load() -> Option<UtmSettings>` trims each variable and checks its shape.
///     Its sibling is today's `utmctlCommand`,
/// `utmctlTimeoutMs` and `utmDataDir`.
/// Why:
///     A malformed value is handed over to today's precise refusal before the Mac is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function load() { return { command: utmctlCommand(), timeoutMs: utmctlTimeoutMs(), dataDir: utmDataDir() }; }
/// ```
impl UtmSettings {
    /// Read the three settings,
    /// or nothing when one is malformed.
    pub(crate) fn load(who: &WhoAsked) -> Option<UtmSettings> {
        let command_value: &str = who.environment_text(UTMCTL_COMMAND_ENV).unwrap_or_default();
        let command_trimmed: String = trim_javascript(command_value).to_owned();
        let command: Vec<String> = if command_trimmed.is_empty() {
            vec![String::from(DEFAULT_UTMCTL_COMMAND)]
        } else {
            let (executable, leading) = parse_json_command(command_trimmed.as_str())?;
            let mut words: Vec<String> = Vec::with_capacity(leading.len() + 1);
            words.push(executable);
            words.extend(leading);
            words
        };
        let timeout_value: &str = who.environment_text(UTMCTL_TIMEOUT_ENV).unwrap_or_default();
        let timeout_trimmed: String = trim_javascript(timeout_value).to_owned();
        let timeout_ms: u64 = if timeout_trimmed.is_empty() {
            DEFAULT_UTMCTL_TIMEOUT_MS
        } else {
            let parsed: i64 = timeout_trimmed.parse::<i64>().ok()?;
            if parsed <= 0 {
                return Option::None;
            }
            u64::try_from(parsed).ok()?
        };
        let data_value: &str = who.environment_text(UTM_DATA_DIR_ENV).unwrap_or_default();
        let data_trimmed: String = trim_javascript(data_value).to_owned();
        let data_dir: PathBuf = if data_trimmed.is_empty() {
            let home: &str = who
                .home()
                .and_then(std::path::Path::to_str)
                .unwrap_or_default();
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("mvm")
                .join("utm")
        } else {
            PathBuf::from(data_trimmed)
        };
        return Some(UtmSettings {
            command,
            timeout_ms,
            data_dir,
        });
    }
}
