//! What:
//!     Names mvm's own folder and files on a Windows host,
//!     quotes PowerShell text,
//!     and runs the small host file operations notes need.
//! Why:
//!     Notes live under `C:\ProgramData\mvm` or the folder `MVM_HOST_ROOT_FOLDER` names,
//!     and legacy notes are moved into their own files with two host commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-files.ts
//! ```

/// Import the environment reader for the host root override.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     `MVM_HOST_ROOT_FOLDER` moves mvm's folder on throwaway hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's code trims the override and failure text the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the base64,
/// UTF-16LE and unique-name helpers from the SSH layer.
/// What:
///     These encode a PowerShell command line and name a temporary file.
///     Their sibling is Node's `Buffer` and `randomUUID`.
/// Why:
///     A Windows host receives scripts as UTF-16LE base64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(...).toString('base64').
/// ```
use crate::ssh_to_a_host::{
    base64_decode_lenient,
    base64_encode,
    unique_token,
    utf16le_bytes,
};

/// Import the host call functions and their answer type.
/// What:
///     `run_on_host` runs a command-line PowerShell script,
///     `run_on_host_power_shell` sends a script over standard input and
///     `HostCommandAnswer` holds the streams and status.
///     Their sibling is today's `runOnHost` and `runHostPowerShell`.
/// Why:
///     Reading notes runs on the command line,
/// while writes and removals use the standard-input bootstrap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from '../hosts/ssh-command-run.ts';
/// ```
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    run_on_host_power_shell,
};

/// Import the provider text masking and excerpt.
/// What:
///     `mask_gcloud_text` masks addresses,
///     identifiers and links and cuts a long text to its two ends.
///     Its sibling is today's `maskProviderTokens` with `excerptOfCommandOutput`.
/// Why:
///     A host failure quotes the host's words without an address or a whole key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskProviderTokens } from '../mask-provider-identifiers.ts';
/// ```
use crate::gcloud_text_masking::mask_gcloud_text;

/// Environment variable moving mvm's folder on a host,
/// copied from `HOST_ROOT_FOLDER_ENV` in `package/mvm/cli/src/backend/hosts/host-files.ts:28`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_ROOT_FOLDER_ENV = 'MVM_HOST_ROOT_FOLDER';
/// ```
const HOST_ROOT_FOLDER_ENV: &str = "MVM_HOST_ROOT_FOLDER";

/// Default folder mvm keeps its own files in on a Windows host,
/// copied from `defaultRootFolder('windows')` in `package/mvm/cli/src/backend/hosts/host-files.ts:48`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_WINDOWS_ROOT = String.raw`C:\ProgramData\mvm`;
/// ```
const DEFAULT_WINDOWS_ROOT: &str = "C:\\ProgramData\\mvm";

/// Root folder of mvm's own files on the Windows host,
/// or the override.
/// What:
///     `pub(crate) fn host_root_folder() -> String` reads the trimmed override or today's default.
///     Its sibling is today's `hostRootFolder('windows')`.
/// Why:
///     Notes and attempt folders live under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostRootFolder() { const override = (process.env.MVM_HOST_ROOT_FOLDER ?? '').trim(); return override === '' ? String.raw`C:\ProgramData\mvm` : override; }
/// ```
pub(crate) fn host_root_folder() -> String {
    let override_text: String = env::var(HOST_ROOT_FOLDER_ENV).unwrap_or_default();
    let trimmed: String = trim_javascript(override_text.as_str()).to_owned();
    if trimmed.is_empty() {
        return String::from(DEFAULT_WINDOWS_ROOT);
    }
    return trimmed;
}

/// Join one child path onto a host folder with its own separator.
/// What:
///     `pub(crate) fn host_folder_child_path(child: &str, folder: &str) -> String` uses `/` when the folder has only forward slashes and `\` otherwise.
///     Its sibling is today's `hostFolderChildPath`.
/// Why:
///     A throwaway root spelled with forward slashes and a Windows root both name paths the host and tests read alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostFolderChildPath({ child, folder }) { return folder.includes('/') && !folder.includes('\\') ? `${folder}/${child}` : `${folder}\\${child}`; }
/// ```
pub(crate) fn host_folder_child_path(
    child: &str,
    folder: &str,
) -> String {
    let uses_forward: bool = folder.contains('/') && !folder.contains('\\');
    if uses_forward {
        return format!("{folder}/{child}");
    }
    return format!("{folder}\\{child}");
}

/// Folder holding one note file per create attempt.
/// What:
///     `pub(crate) fn notes_folder_path(root: &str) -> String` joins `notes` onto the root.
///     Its sibling is today's `hostNotesFolderPath`.
/// Why:
///     Notes are read and written under this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostNotesFolderPath = () => hostFolderChildPath({ child: 'notes', folder: hostRootFolder() });
/// ```
pub(crate) fn notes_folder_path(root: &str) -> String {
    return host_folder_child_path("notes", root);
}

/// Path of the old single notes file.
/// What:
///     `pub(crate) fn legacy_notes_path(root: &str) -> String` joins `notes.json` onto the root.
///     Its sibling is today's `hostNotesPath`.
/// Why:
///     An old file is read once and moved into the notes folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostNotesPath = () => hostFolderChildPath({ child: 'notes.json', folder: hostRootFolder() });
/// ```
pub(crate) fn legacy_notes_path(root: &str) -> String {
    return host_folder_child_path("notes.json", root);
}

/// Path of one attempt's note file inside the notes folder.
/// What:
///     `pub(crate) fn note_path(folder: &str, attempt: &str) -> String` joins `<attempt>.json` onto the folder.
///     Its sibling is today's `hostNotePath`.
/// Why:
///     Legacy notes are written to this path and removed from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostNotePath = ({ attempt, os }) => hostFolderChildPath({ child: `${attempt}.json`, folder: hostNotesFolderPath(os) });
/// ```
pub(crate) fn note_path(
    folder: &str,
    attempt: &str,
) -> String {
    return host_folder_child_path(format!("{attempt}.json").as_str(), folder);
}

/// Path of one attempt's note file under today's notes folder.
/// What:
///     `pub(crate) fn note_file_path(attempt: &str) -> String` joins the attempt's file onto the notes folder under the host root.
///     Its sibling is today's `hostNotePath` with `os: 'windows'`.
/// Why:
///     An ended machine's note is removed at this path by both the listing clean-up and the destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hostNotePath({ attempt, os: 'windows' });
/// ```
pub(crate) fn note_file_path(attempt: &str) -> String {
    let root: String = host_root_folder();
    let folder: String = notes_folder_path(root.as_str());
    return note_path(folder.as_str(), attempt);
}

/// Quote text as one PowerShell single-quoted string.
/// What:
///     `pub(crate) fn power_shell_quote(text: &str) -> String` doubles each single quote inside outer quotes.
///     Its sibling is today's `powerShellQuote` and `powerShellSingleQuoted`.
/// Why:
///     Host paths and identifiers are embedded in PowerShell scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellQuote = (text) => `'${text.replaceAll("'", "''")}'`;
/// ```
pub(crate) fn power_shell_quote(text: &str) -> String {
    let doubled: String = text.replace('\'', "''");
    return format!("'{doubled}'");
}

/// Build the words that carry one PowerShell script on the command line.
/// What:
///     `pub(crate) fn windows_power_shell_words(script: &str) -> Vec<String>` UTF-16LE encodes and base64 encodes the script after `-EncodedCommand`.
///     Its sibling is today's `scriptWords` for Windows.
/// Why:
///     Notes are read with one script on the command line and no standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = ['powershell', '-NoProfile', '-NonInteractive', '-EncodedCommand', Buffer.from(script, 'utf16le').toString('base64')];
/// ```
pub(crate) fn windows_power_shell_words(script: &str) -> Vec<String> {
    let encoded: String = base64_encode(utf16le_bytes(script).as_slice());
    return vec![
        String::from("powershell"),
        String::from("-NoProfile"),
        String::from("-NonInteractive"),
        String::from("-EncodedCommand"),
        encoded,
    ];
}

/// Quote the host's words after a failed command's status.
/// What:
///     `pub(crate) fn host_command_failure_detail(answer: &HostCommandAnswer) -> String` trims both streams,
///     masks identifiers and cuts both ends,
///     or answers empty text when the host said nothing.
///     Its sibling is today's `hostCommandFailureDetail`.
/// Why:
///     A failure names its status and quotes the host's own words without leaking a key or address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostCommandFailureDetail({ stderr, stdout }) { const said = `${(stderr ?? '').trim()}\n${(stdout ?? '').trim()}`.trim(); return said === '' ? '' : `: ${excerptOfCommandOutput(maskProviderTokens({ text: said }))}`; }
/// ```
pub(crate) fn host_command_failure_detail(answer: &HostCommandAnswer) -> String {
    let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
    let stdout_trimmed: String = trim_javascript(answer.stdout.as_str()).to_owned();
    let joined: String = format!("{stderr_trimmed}\n{stdout_trimmed}");
    let said: String = trim_javascript(joined.as_str()).to_owned();
    if said.is_empty() {
        return String::new();
    }
    let masked: String = mask_gcloud_text(Option::None, said.as_str());
    return format!(": {masked}");
}

/// Quote only the host's standard error after a failed file read.
/// What:
///     `pub(crate) fn host_file_read_failure_detail(stderr: &str) -> String` masks and cuts standard error alone.
///     Its sibling is today's `hostFileReadFailureDetail`.
/// Why:
///     A read's standard output is file content and must never enter an error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostFileReadFailureDetail({ stderr }) { return hostCommandFailureDetail({ stderr }); }
/// ```
pub(crate) fn host_file_read_failure_detail(stderr: &str) -> String {
    let trimmed: String = trim_javascript(stderr).to_owned();
    if trimmed.is_empty() {
        return String::new();
    }
    let masked: String = mask_gcloud_text(Option::None, trimmed.as_str());
    return format!(": {masked}");
}

/// Create a text file on the host only when it stands not there.
/// What:
///     `pub(crate) fn create_host_file_exclusively` writes the base64 text to a temporary file under the root and moves it without replacing.
///     Its sibling is today's `createHostFileExclusively`.
/// Why:
///     Two readers moving the same legacy note at once create the note file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function createHostFileExclusively({ alias, os, path, text }) { ... }
/// ```
pub(crate) fn create_host_file_exclusively(
    host: &mut HostSsh,
    alias: &str,
    root: &str,
    path: &str,
    text: &str,
) -> Result<(), String> {
    let encoded: String = base64_encode(text.as_bytes());
    let folder: String = folder_of(path);
    let temp: String = format!("{root}\\hold-{}.tmp", unique_token());
    let script: String = format!(
        "New-Item -ItemType Directory -Force -Path {} | Out-Null; [System.IO.File]::WriteAllBytes({}, [Convert]::FromBase64String({})); try {{ [IO.File]::Move({}, {}); Write-Output 'CREATED' }} catch {{ Write-Output 'EXISTS' }}; if (Test-Path -LiteralPath {}) {{ Remove-Item -LiteralPath {} -Force }}",
        power_shell_quote(folder.as_str()),
        power_shell_quote(temp.as_str()),
        power_shell_quote(encoded.as_str()),
        power_shell_quote(temp.as_str()),
        power_shell_quote(path),
        power_shell_quote(temp.as_str()),
        power_shell_quote(temp.as_str())
    );
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host_power_shell(host, alias, script.as_str(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    if answer.status != 0 {
        return Err(format!(
            "creating {path} on host {alias} failed with status {}{}",
            answer.status,
            host_command_failure_detail(&answer)
        ));
    }
    return Ok(());
}

/// Remove a file on the host,
/// doing nothing when it stands not there.
/// What:
///     `pub(crate) fn remove_host_file` runs a guarded PowerShell removal.
///     Its sibling is today's `removeHostFile`.
/// Why:
///     A legacy notes file or an ended machine's note goes only when it exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeHostFile({ alias, os, path }) { ... }
/// ```
pub(crate) fn remove_host_file(
    host: &mut HostSsh,
    alias: &str,
    path: &str,
) -> Result<(), String> {
    let quoted: String = power_shell_quote(path);
    let script: String = format!(
        "if (Test-Path -LiteralPath {quoted}) {{ Remove-Item -LiteralPath {quoted} -Force }}"
    );
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host_power_shell(host, alias, script.as_str(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    if answer.status != 0 {
        return Err(format!(
            "removing {path} on host {alias} failed with status {}{}",
            answer.status,
            host_command_failure_detail(&answer)
        ));
    }
    return Ok(());
}

/// Read a text file on the host as UTF-8 from its bytes,
/// or empty text when it stands not there.
/// What:
///     `pub(crate) fn read_host_text` runs a guarded PowerShell read that writes base64 bytes and decodes them.
///     Its sibling is today's `readHostText`.
/// Why:
///     A making Windows Sandbox note's identity stands in its attempt folder alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readHostText({ alias, os, path }) { const answer = await runFileScript({ alias, os, windowsScript: `if (Test-Path -LiteralPath '${path}') { [Console]::Out.Write(...ToBase64String(...)) }` }); ... return Buffer.from(answer.stdout, 'base64').toString('utf8'); }
/// ```
pub(crate) fn read_host_text(
    host: &mut HostSsh,
    alias: &str,
    path: &str,
) -> Result<String, String> {
    let quoted: String = power_shell_quote(path);
    let script: String = format!(
        "if (Test-Path -LiteralPath {quoted}) {{ [Console]::Out.Write([Convert]::ToBase64String([IO.File]::ReadAllBytes({quoted}))) }}"
    );
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host_power_shell(host, alias, script.as_str(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    if answer.status != 0 {
        let detail: String = host_file_read_failure_detail(answer.stderr.as_str());
        return Err(format!(
            "reading {path} on host {alias} failed with status {}{detail}",
            answer.status
        ));
    }
    let bytes: Vec<u8> = base64_decode_lenient(answer.stdout.as_str());
    return Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned());
}

/// Folder part of a path,
/// before its last slash or backslash.
/// What:
///     `fn folder_of(path: &str) -> String` cuts before the last separator,
/// empty when none.
///     Its sibling is today's `folderOf`.
/// Why:
///     The exclusive create makes the target's folder before moving the file into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOf = (path) => path.slice(0, Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\')));
/// ```
fn folder_of(path: &str) -> String {
    let slash: Option<usize> = path.rfind('/');
    let backslash: Option<usize> = path.rfind('\\');
    let cut: Option<usize> = match (slash, backslash) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(only), None) | (None, Some(only)) => Some(only),
        (None, None) => Option::None,
    };
    return match cut {
        Some(index) => path[..index].to_owned(),
        None => String::new(),
    };
}
