//! What:
//!     Decides whether a `destroy` call is the plain case this program answers
//!     from the caller's words and the host's filesystem alone,
//!     and words today's refusal of an invalid Google Cloud machine name.
//! Why:
//!     Beam's and Podman's destroy calls share these checks,
//!     and an invalid name,
//!     a logger that would speak differently,
//!     an unknown HOME or an existing host folder is handed over before any provider call or record change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/machine-name-rules.ts, backend/beam/destroy-and-list.ts and logger console.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The logger settings and home folder belong to the caller of this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the error kind that reports an absent path.
/// What:
///     `ErrorKind::NotFound` names a missing path,
/// and `NotADirectory` a parent that is a file.
///     Its sibling `ErrorKind::PermissionDenied` is a path the process may not search.
/// Why:
///     Only those two kinds say no folder stands at the machine's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;

/// Import the filesystem call that checks whether a path exists.
/// What:
///     `std::fs::metadata` follows links and answers a path's facts or an error.
///     Its sibling `symlink_metadata` reads the link itself instead.
/// Why:
///     Today's `pathExists` follows links and treats only an absent path as no folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The home folder and the machine's host folder are joined and borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the prefix mvm gives every machine name.
/// What:
///     `VM_PREFIX` is the text `mvm-` that the name limits count.
///     Its sibling is the caller's unprefixed word.
/// Why:
///     Both name validators measure the full name with this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Longest full Beam machine name mvm may ask for,
/// copied from `BEAM_FULL_NAME_MAX_CHARS` in `package/mvm/cli/src/backend/machine-name-rules.ts:16`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_FULL_NAME_MAX_CHARS = 24;
/// ```
const BEAM_FULL_NAME_MAX_CHARS: usize = 24;

/// Longest Compute Engine instance name the provider-record path validator accepts,
/// copied from `MAX_GCLOUD_NAME_LENGTH` in `package/mvm/cli/src/backend/machine-name-rules.ts:147`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_GCLOUD_NAME_LENGTH = 63;
/// ```
const GCLOUD_NAME_MAX_LENGTH: usize = 63;

/// Path parts of the account's `vms` folder under HOME,
/// copied from `DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts:25` and `:83`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MVM_VMS_FOLDER_PARTS = ['.local', 'share', 'mvm', 'vms'];
/// ```
const MVM_VMS_FOLDER_PARTS: [&str; 4] = [".local", "share", "mvm", "vms"];

/// Env var today's logger probes for debug level,
/// copied from `detectVerbose` in `package/logger/core/src/sink/console.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MONOCHROMATIC_VERBOSE === 'true';
/// ```
const VERBOSE_ENV: &str = "MONOCHROMATIC_VERBOSE";

/// Env var today's console sink reads for its destination,
/// copied from `consoleSinkDestination` in `package/logger/core/src/sink/console.ts:156`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MONOCHROMATIC_LOG_CONSOLE;
/// ```
const LOG_CONSOLE_ENV: &str = "MONOCHROMATIC_LOG_CONSOLE";

/// Whether the logger would print debug lines or route lines elsewhere.
/// What:
///     `pub(crate) fn logging_differs_from_plain() -> bool` checks `MONOCHROMATIC_VERBOSE` for `true`
///     and `MONOCHROMATIC_LOG_CONSOLE` for `off` or `stderr`.
///     Its sibling is `info_line`,
/// which prints only the plain stdout info line.
/// Why:
///     Debug lines and other destinations belong to today's logger,
/// so this program must hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loggingDiffersFromPlain(): boolean { return process.env.MONOCHROMATIC_VERBOSE === 'true' || ['off', 'stderr'].includes(process.env.MONOCHROMATIC_LOG_CONSOLE ?? ''); }
/// ```
pub(crate) fn logging_differs_from_plain() -> bool {
    return logging_differs_from_plain_for(&WhoAsked::of_this_process());
}

/// Whether the logger would print debug lines or route lines elsewhere for who asked.
/// What:
///     `logging_differs_from_plain_for` reads the same two logger settings from who asked.
///     Its sibling `logging_differs_from_plain` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server keep their own logger settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loggingDiffersFromPlainFor(who) { ... }
/// ```
pub(crate) fn logging_differs_from_plain_for(who: &WhoAsked) -> bool {
    // What: whether verbose mode was asked through the environment.
    // Why:  today's logger then prints debug lines this program does not build.
    if who.environment_text(VERBOSE_ENV) == Some("true") {
        return true;
    }
    // What: the console destination setting, or an absent value.
    // Why:  only `off` and `stderr` send today's info lines somewhere else.
    return match who.environment_text(LOG_CONSOLE_ENV) {
        Some(setting) => setting == "off" || setting == "stderr",
        None => false,
    };
}

/// Whether today's `validateBeamName` accepts one name.
/// What:
///     `pub(crate) fn valid_beam_name(name: &str) -> bool` answers whether `name` is non-empty,
/// only ASCII letters,
/// digits and hyphens,
///     does not start or end with a hyphen,
///     and `mvm-` plus `name` fits Beam's 24-character limit.
///     Its sibling is `validateBeamName`'s refusal sentences,
/// which a hand-over keeps.
/// Why:
///     An invalid name changes nothing,
/// so the call is handed over before any Beam call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validBeamName(name: string): boolean { return name.length > 0 && name.length + 4 <= 24 && !/^-|-$/.test(name) && /^[A-Za-z0-9-]+$/.test(name); }
/// ```
pub(crate) fn valid_beam_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    if name.starts_with('-') || name.ends_with('-') {
        return false;
    }
    // What: whether every character is one a hostname label allows.
    // Why:  today's validator rejects underscores, periods and every other character.
    for byte in name.bytes() {
        if !(byte.is_ascii_alphanumeric() || byte == b'-') {
            return false;
        }
    }
    return VM_PREFIX.len() + name.len() <= BEAM_FULL_NAME_MAX_CHARS;
}

/// Word today's `validateGcloudName` refusal gives for one name,
/// or nothing when it accepts it.
/// What:
///     `pub(crate) fn gcloud_name_error(name: &str) -> Option<String>` checks non-emptiness,
///     the 63-character full-name limit,
///     a lowercase ASCII first letter,
///     a last character that is not a hyphen,
///     and the lowercase letters,
/// digits and hyphens alphabet,
///     answering the first failing sentence.
///     Its sibling is today's `validateGcloudName`.
/// Why:
///     Podman refuses an invalid name in these words before Podman is asked,
///     and the provider-record path validates the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudNameError(name: string): string | undefined { const fullName = `mvm-${name}`; if (name.length === 0) return 'invalid VM name: must not be empty'; if (fullName.length > 63) return `invalid VM name "${name}": machine name ${fullName} exceeds 63 characters`; const first = name[0] ?? ''; if (!(first >= 'a' && first <= 'z')) return `invalid VM name "${name}": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix`; if (name.endsWith('-')) return `invalid VM name "${name}": Google Compute Engine names must end with a letter or digit, not a hyphen`; for (const c of name) if (!/[a-z0-9-]/.test(c)) return `invalid VM name "${name}": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names`; return undefined; }
/// ```
pub(crate) fn gcloud_name_error(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some(String::from("invalid VM name: must not be empty"));
    }
    // What: the full machine name mvm would pass to the provider.
    // Why:  today's limit counts the full name in UTF-16 code units, as JavaScript does.
    let full_name: String = format!("{VM_PREFIX}{name}");
    if full_name.encode_utf16().count() > GCLOUD_NAME_MAX_LENGTH {
        return Some(format!(
            "invalid VM name \"{name}\": machine name {full_name} exceeds {GCLOUD_NAME_MAX_LENGTH} characters"
        ));
    }
    // What: the first character of the caller's name, or nothing when it has none.
    // Why:  the first character must be a lowercase ASCII letter.
    let Some(first) = name.chars().next() else {
        return Some(String::from("invalid VM name: must not be empty"));
    };
    if !first.is_ascii_lowercase() {
        return Some(format!(
            "invalid VM name \"{name}\": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix"
        ));
    }
    if name.ends_with('-') {
        return Some(format!(
            "invalid VM name \"{name}\": Google Compute Engine names must end with a letter or digit, not a hyphen"
        ));
    }
    for character in name.chars() {
        if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-') {
            return Some(format!(
                "invalid VM name \"{name}\": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names"
            ));
        }
    }
    return None;
}

/// Whether today's `validateGcloudName` accepts one name for the provider-record path.
/// What:
///     `pub(crate) fn valid_record_name(name: &str) -> bool` answers whether `gcloud_name_error` accepts `name`.
///     Its sibling is `providerRecordPath`'s own validation.
/// Why:
///     The wrapper reads the record by a path validated this way after the destroy,
///     so a name this check refuses is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validRecordName(name: string): boolean { return gcloudNameError(name) === undefined; }
/// ```
pub(crate) fn valid_record_name(name: &str) -> bool {
    return gcloud_name_error(name).is_none();
}

/// Read the HOME folder today's data folder and host folders stand under.
/// What:
///     `pub(crate) fn home_folder() -> Option<PathBuf>` answers HOME when it is set
///     and not empty,
/// and nothing otherwise.
///     Its sibling is `provider_records_dir`,
/// which reads the same variable.
/// Why:
///     An unset HOME is not the plain case,
/// so the call is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function homeFolder(): string | undefined { const home = process.env.HOME ?? ''; return home === '' ? undefined : home; }
/// ```
pub(crate) fn home_folder() -> Option<PathBuf> {
    return home_folder_for(&WhoAsked::of_this_process());
}

/// Read the HOME folder of who asked.
/// What:
///     `home_folder_for` answers who asked's home when it is text and not empty.
///     Its sibling `home_folder` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server have homes of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function homeFolderFor(who) { ... }
/// ```
pub(crate) fn home_folder_for(who: &WhoAsked) -> Option<PathBuf> {
    // What: the caller's home folder, when one is known.
    // Why:  an unset home leaves the host folder unknown.
    let home: &Path = who.home()?;
    // What: the home folder as UTF-8 text.
    // Why:  today's reader refuses a home that is not text.
    let home_text: &str = home.to_str()?;
    if home_text.is_empty() {
        return None;
    }
    // What: the home folder as a path.
    // Why:  the vms folder is joined under it.
    return Some(PathBuf::from(home_text));
}

/// Build the account's `vms` folder under HOME.
/// What:
///     `pub(crate) fn vms_folder(home: &Path) -> PathBuf` joins `.local`,
/// `share`,
/// `mvm` and `vms` under HOME.
///     Its sibling is today's `VMS_DIR`.
/// Why:
///     Both the leftovers listing and a machine's host folder read this same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vmsFolder(home: string): string { return join(home, '.local', 'share', 'mvm', 'vms'); }
/// ```
pub(crate) fn vms_folder(home: &Path) -> PathBuf {
    // What: the folder path as it is joined piece by piece.
    // Why:  this is the directory every machine's folder stands under.
    let mut folder: PathBuf = home.to_path_buf();
    for part in MVM_VMS_FOLDER_PARTS {
        folder.push(part);
    }
    return folder;
}

/// Build one machine's host folder under the account's `vms` directory.
/// What:
///     `pub(crate) fn machine_folder(home: &Path, name: &str) -> PathBuf` joins `.local`,
/// `share`,
/// `mvm`,
/// `vms` and the machine name under HOME.
///     Its sibling is today's `machineFolder`.
/// Why:
///     A folder that stands there is today's folder-removal case,
/// which is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineFolder(home: string, name: string): string { return join(home, '.local', 'share', 'mvm', 'vms', name); }
/// ```
pub(crate) fn machine_folder(
    home: &Path,
    name: &str,
) -> PathBuf {
    // What: the machine's folder inside the account's vms folder.
    // Why:  the same path names the folder in today's no-machine sentence and in a leftovers line.
    let mut folder: PathBuf = vms_folder(home);
    folder.push(name);
    return folder;
}

/// Whether a folder stands at one machine's path.
/// What:
///     `pub(crate) fn folder_stands(folder: &Path) -> Option<bool>` answers `Some(true)` when the path exists,
/// `Some(false)` when it is absent or its parent is a file,
///     and nothing when the probe cannot decide.
///     Its sibling is today's `pathExists`.
/// Why:
///     Only a confidently absent folder is the plain case;
/// every other answer hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderStands(folder: string): Promise<boolean | undefined> { try { await access(folder); return true; } catch (error) { if (error.code === 'ENOENT' || error.code === 'ENOTDIR') return false; throw error; } }
/// ```
pub(crate) fn folder_stands(folder: &Path) -> Option<bool> {
    return match fs::metadata(folder) {
        // A path that exists is a folder case this program hands over.
        Ok(_) => Some(true),
        // An absent path, or one whose parent is a file, is today's "no folder".
        Err(error)
            if error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory =>
        {
            Some(false)
        }
        // A probe that cannot tell is not the plain case.
        Err(_) => None,
    };
}
