//! What:
//!     Names mvm's own folder and files on a Windows host or a Mac,
//!     quotes words for PowerShell and the Mac's shell,
//!     and runs the small host file operations notes need.
//! Why:
//!     Notes live under `C:\ProgramData\mvm` or `/Volumes/MacData/mvm` or the folder `MVM_HOST_ROOT_FOLDER` names,
//!     and legacy notes are moved into their own files with host commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-files.ts and host-note-files.ts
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

/// Import the counter that gives a temporary file its own name.
/// What:
///     `AtomicU64` counts names across threads without a lock.
///     Its sibling `Mutex<u64>` would lock for each name.
/// Why:
///     Two host file writes in the same process must never share one temporary name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: randomUUID() gives each temporary name its own text.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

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

/// Import the one spelling of a word inside a shell command.
/// What:
///     `shell_quote` quotes bytes so bash,
///     zsh,
///     ksh,
///     fish and pwsh read one word.
///     Its sibling was a hand-written single-quote wrapper.
/// Why:
///     The Mac's shell is not PowerShell,
///     and every word sent there is quoted with this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './shell-quote.ts';
/// ```
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;

/// Import the base64 engine the host protocols carry text in.
/// What:
///     `Engine` encodes and decodes base64 and `STANDARD_PAD_INDIFFERENT` reads padded or bare standard base64.
///     Its sibling `STANDARD` refuses padding that is absent.
/// Why:
///     Note files and PowerShell script words travel as base64 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(...).toString('base64').
/// ```
use base64::{
    Engine as _,
    engine::general_purpose::STANDARD_PAD_INDIFFERENT,
};

/// Import the host call functions and their answer type.
/// What:
///     `run_on_host` runs a command-line script,
///     `run_on_host_power_shell` sends a PowerShell script over standard input and
///     `HostCommandAnswer` holds the streams and status.
///     Their sibling is today's `runOnHost` and `runHostPowerShell`.
/// Why:
///     Mac files run as `sh -c` while Windows files use PowerShell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from '../hosts/ssh-command-run.ts';
/// ```
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    run_on_host,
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

/// Default folder mvm keeps its own files in on the Mac,
/// copied from `defaultRootFolder('macos')` in `package/mvm/cli/src/backend/hosts/host-files.ts:48`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_MACOS_ROOT = '/Volumes/MacData/mvm';
/// ```
const DEFAULT_MACOS_ROOT: &str = "/Volumes/MacData/mvm";

/// Counter that gives each temporary host file its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const randomUUID = crypto.randomUUID;
/// ```
static TEMPORARY_NAME_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Which operating system a host runs,
/// so its paths and scripts take the right form.
/// What:
///     `HostOs` has `Windows` and `Macos`,
///     the two kinds of host mvm makes machines on.
///     Its sibling is today's `HostOs` string union.
/// Why:
///     Paths and shell quoting differ between PowerShell and the Mac's shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostOs = 'windows' | 'macos';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostOs {
    /// A Windows host whose shell is PowerShell.
    Windows,
    /// A Mac whose shell is `sh`.
    Macos,
}

/// Root folder of mvm's own files on the host,
/// or the override.
/// What:
///     `pub(crate) fn host_root_folder(os: HostOs) -> String` reads the trimmed override or that host's default.
///     Its sibling is today's `hostRootFolder(os)`.
/// Why:
///     Notes and attempt folders live under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostRootFolder(os) { const override = (process.env.MVM_HOST_ROOT_FOLDER ?? '').trim(); return override === '' ? (os === 'macos' ? '/Volumes/MacData/mvm' : String.raw`C:\ProgramData\mvm`) : override; }
/// ```
pub(crate) fn host_root_folder(os: HostOs) -> String {
    let override_text: String = env::var(HOST_ROOT_FOLDER_ENV).unwrap_or_default();
    let trimmed: String = trim_javascript(override_text.as_str()).to_owned();
    if trimmed.is_empty() {
        return if os == HostOs::Macos {
            String::from(DEFAULT_MACOS_ROOT)
        } else {
            String::from(DEFAULT_WINDOWS_ROOT)
        };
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

/// Quote text as one word for the Mac's shell.
/// What:
///     `pub(crate) fn posix_quote(text: &str) -> String` quotes the text with the shared shell quoter.
///     Its sibling is today's `posixQuote`.
/// Why:
///     Paths,
///     identifiers and whole scripts reach `sh -c` as one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const posixQuote = (text) => `'${text.replaceAll("'", "'\\''")}'`;
/// ```
pub(crate) fn posix_quote(text: &str) -> String {
    return shell_quote(text.as_bytes());
}

/// Encode bytes as standard base64 text.
/// What:
///     `pub(crate) fn base64_encode(bytes: &[u8]) -> String` writes base64 with padding.
///     Its sibling `decode_base64_lenient`.
/// Why:
///     PowerShell script words and note files travel as base64 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encode = (bytes) => Buffer.from(bytes).toString('base64');
/// ```
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    return STANDARD_PAD_INDIFFERENT.encode(bytes);
}

/// Decode base64 text the way Node reads it.
/// What:
///     `pub(crate) fn decode_base64_lenient(text: &str) -> Vec<u8>` skips other characters and decodes with or without padding.
///     Its sibling is `base64_encode`.
/// Why:
///     Note files and the old notes file arrive as base64 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decode = (text) => Buffer.from(text, 'base64');
/// ```
pub(crate) fn decode_base64_lenient(text: &str) -> Vec<u8> {
    let filtered: String = text
        .chars()
        .filter(|character| {
            return character.is_ascii_alphanumeric() || matches!(character, '+' | '/' | '=');
        })
        .collect();
    return STANDARD_PAD_INDIFFERENT
        .decode(filtered.as_bytes())
        .unwrap_or_default();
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
    let mut utf16le: Vec<u8> = Vec::new();
    for unit in script.encode_utf16() {
        utf16le.extend_from_slice(&unit.to_le_bytes());
    }
    let encoded: String = base64_encode(utf16le.as_slice());
    return vec![
        String::from("powershell"),
        String::from("-NoProfile"),
        String::from("-NonInteractive"),
        String::from("-EncodedCommand"),
        encoded,
    ];
}

/// Build the words that run one script on the host.
/// What:
///     `fn script_words` gives the Mac `sh -c` with the quoted script and Windows PowerShell with the encoded script.
///     Its sibling is today's `scriptWords`.
/// Why:
///     Each host shell parses its command words its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptWords({ os, macScript, windowsScript }) { return os === 'macos' ? ['sh', '-c', posixQuote(macScript)] : ['powershell', '-NoProfile', '-NonInteractive', '-EncodedCommand', encode(windowsScript)]; }
/// ```
fn script_words(
    os: HostOs,
    mac_script: &str,
    windows_script: &str,
) -> Vec<String> {
    if os == HostOs::Macos {
        return vec![
            String::from("sh"),
            String::from("-c"),
            posix_quote(mac_script),
        ];
    }
    return windows_power_shell_words(windows_script);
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

/// Run one script about a file on the host.
/// What:
///     `fn run_file_script` sends the Mac script to `sh -c` and the Windows script to PowerShell over standard input.
///     Its sibling is today's `runFileScript`.
/// Why:
///     A Windows script that carries a file's content is soon longer than its command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runFileScript({ alias, macScript, os, windowsScript }) { if (os === 'windows') return await runHostPowerShell({ alias, script: windowsScript }); return await runOnHost({ alias, words: scriptWords({ macScript, os, windowsScript }) }); }
/// ```
fn run_file_script(
    host: &mut HostSsh,
    alias: &str,
    os: HostOs,
    mac_script: &str,
    windows_script: &str,
) -> Result<HostCommandAnswer, String> {
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    if os == HostOs::Windows {
        return match run_on_host_power_shell(host, alias, windows_script, Option::None, deadline_ms)
        {
            Ok(answer) => Ok(answer),
            Err(error) => Err(error.message),
        };
    }
    let words: Vec<String> = script_words(HostOs::Macos, mac_script, windows_script);
    return match run_on_host(host, alias, words.as_slice(), Option::None, deadline_ms) {
        Ok(answer) => Ok(answer),
        Err(error) => Err(error.message),
    };
}

/// Read a text file on the Mac as UTF-8 from its bytes,
/// or answer empty text when it stands not there.
/// What:
///     `pub(crate) fn read_text_file_on_mac` runs the base64 read script and decodes standard output.
///     Its sibling is today's `readHostText({ os: 'macos' })`.
/// Why:
///     The starter and maker process records are read from attempt folders on the Mac.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readHostText({ alias, os, path }) { return (await readHostBytes({ alias, os, path })).toString('utf8'); }
/// ```
pub(crate) fn read_text_file_on_mac(
    host: &mut HostSsh,
    alias: &str,
    path: &str,
) -> Result<String, String> {
    let quoted: String = posix_quote(path);
    let mac_script: String =
        format!("if [ -f {quoted} ]; then base64 < {quoted} | tr -d \"\\n\\r\"; fi");
    let answer: HostCommandAnswer =
        run_file_script(host, alias, HostOs::Macos, mac_script.as_str(), "")?;
    if answer.status != 0 {
        return Err(format!(
            "reading {path} on host {alias} failed with status {}{}",
            answer.status,
            host_file_read_failure_detail(answer.stderr.as_str())
        ));
    }
    let bytes: Vec<u8> = decode_base64_lenient(answer.stdout.as_str());
    return Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned());
}

/// Build a temporary file path inside the host's root folder.
/// What:
///     `fn host_temp_file_path` joins a fresh `hold-<id>.tmp` name onto the root with that host's separator.
///     Its sibling is today's `hostTempFilePath`.
/// Why:
///     An exclusive create writes a temporary file and links it into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostTempFilePath = (os) => os === 'macos' ? `${root}/hold-${randomUUID()}.tmp` : `${root}\\hold-${randomUUID()}.tmp`;
/// ```
fn host_temp_file_path(
    os: HostOs,
    root: &str,
) -> String {
    let count: u64 = TEMPORARY_NAME_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name: String = format!("hold-{}-{count}.tmp", std::process::id());
    if os == HostOs::Macos {
        return format!("{root}/{name}");
    }
    return format!("{root}\\{name}");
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
    os: HostOs,
    root: &str,
    path: &str,
    text: &str,
) -> Result<(), String> {
    let encoded: String = base64_encode(text.as_bytes());
    let folder: String = folder_of(path);
    let temp: String = host_temp_file_path(os, root);
    let windows_script: String = format!(
        "New-Item -ItemType Directory -Force -Path {} | Out-Null; [System.IO.File]::WriteAllBytes({}, [Convert]::FromBase64String({})); try {{ [IO.File]::Move({}, {}); Write-Output 'CREATED' }} catch {{ Write-Output 'EXISTS' }}; if (Test-Path -LiteralPath {}) {{ Remove-Item -LiteralPath {} -Force }}",
        power_shell_quote(folder.as_str()),
        power_shell_quote(temp.as_str()),
        power_shell_quote(encoded.as_str()),
        power_shell_quote(temp.as_str()),
        power_shell_quote(path),
        power_shell_quote(temp.as_str()),
        power_shell_quote(temp.as_str())
    );
    let mac_script: String = format!(
        "mkdir -p {} && printf %s {} | base64 -d > {} && if ln -- {} {} 2>/dev/null; then printf CREATED; else printf EXISTS; fi; rm -f -- {}",
        posix_quote(folder.as_str()),
        posix_quote(encoded.as_str()),
        posix_quote(temp.as_str()),
        posix_quote(temp.as_str()),
        posix_quote(path),
        posix_quote(temp.as_str())
    );
    let answer: HostCommandAnswer = run_file_script(
        host,
        alias,
        os,
        mac_script.as_str(),
        windows_script.as_str(),
    )?;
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
///     `pub(crate) fn remove_host_file` runs a guarded or forced removal.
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
    os: HostOs,
    path: &str,
) -> Result<(), String> {
    let quoted: String = posix_quote(path);
    let windows_script: String = format!(
        "if (Test-Path -LiteralPath {}) {{ Remove-Item -LiteralPath {} -Force }}",
        power_shell_quote(path),
        power_shell_quote(path)
    );
    let mac_script: String = format!("rm -f -- {quoted}");
    let answer: HostCommandAnswer = run_file_script(
        host,
        alias,
        os,
        mac_script.as_str(),
        windows_script.as_str(),
    )?;
    if answer.status != 0 {
        return Err(format!(
            "removing {path} on host {alias} failed with status {}{}",
            answer.status,
            host_command_failure_detail(&answer)
        ));
    }
    return Ok(());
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
