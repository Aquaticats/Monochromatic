//! What:
//!     Uploads one file into a Hyper-V host's folder through scp,
//!     and names the local data folder and configured upload command.
//! Why:
//!     The Windows exec scripts travel as files copied by scp,
//!     and the machine key and upload scratch stand in the Hyper-V data folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/create-local-files.ts, base-image-upload.ts and local-paths.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each upload reads its data folder,
///command and environment from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem calls for the upload scratch.
/// What:
///     `fs::DirBuilder` makes the private scratch folder,
///     and `fs::remove_dir_all` removes it.
///     Their sibling `fs::create_dir_all` takes no explicit mode.
/// Why:
///     Each upload needs a private local file beside its command and removes it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
/// ```
/// Import the filesystem calls for the upload scratch.
use std::fs;
/// Import the Unix mode extension for the private scratch folder.
use std::os::unix::fs::DirBuilderExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes.
///     Its sibling `str::trim` follows Unicode White_Space.
/// Why:
///     The data-folder override and the failure detail are trimmed the way today's program trims them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared host folder helper that cuts a path before its last separator.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    folder_of,
    power_shell_quote,
};
/// Import the shared host call,
/// socket and program runner helpers.
/// What:
///     `run_on_host_power_shell` starts the folder-making PowerShell call,
///     `socket_folder`,
/// `socket_path`,
/// `kept_only_options`,
/// `open_host_connection` and `host_connection_stands` carry the scp call over the kept connection,
///     `unique_token` names the scratch folder,
///     and `run_program` runs the configured scp with its deadline.
///     Their sibling is today's `uploadBaseFile` and `writeHostBinary`.
/// Why:
///     The upload makes its folder on the host and copies the file over the same kept connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeHostBinary } from './backend/hyper-v/create-local-files.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    command_from_variable_for,
    run_program_for,
};
/// Import the SSH host caller and its socket and PowerShell helpers.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostError,
    HostSsh,
    SocketFolder,
    host_connection_stands,
    kept_only_options,
    open_host_connection,
    run_on_host_power_shell,
    socket_folder_for,
    socket_path_for,
    unique_token,
};

/// Environment variable naming the local folder machine keys and uploads are kept in,
/// copied from `HYPER_V_DATA_DIR_ENV` in `package/mvm/cli/src/backend/hyper-v/operations.ts:71`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_DATA_DIR_ENV = 'MVM_HYPER_V_DATA_DIR';
/// ```
const HYPER_V_DATA_DIR_ENV: &str = "MVM_HYPER_V_DATA_DIR";

/// Environment variable naming the command that runs `scp`,
/// copied from `HOST_SCP_COMMAND_ENV` in `package/mvm/cli/src/backend/hyper-v/base-image-facts.ts:81`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_SCP_COMMAND_ENV = 'MVM_HOST_SCP_COMMAND';
/// ```
const HOST_SCP_COMMAND_ENV: &str = "MVM_HOST_SCP_COMMAND";

/// Longest one upload to a host may take before it is ended,
/// copied from `UPLOAD_TIMEOUT_MS` in `package/mvm/cli/src/backend/hyper-v/base-image-upload.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UPLOAD_TIMEOUT_MS = 1_800_000;
/// ```
const UPLOAD_TIMEOUT_MS: u64 = 1_800_000;

/// Longest making the upload folder on the host may take,
/// copied from the `deadlineMs: 60_000` in `writeHostBinary` in `package/mvm/cli/src/backend/hyper-v/create-local-files.ts:258`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runHostPowerShell({ alias, deadlineMs: 60_000, script });
/// ```
const MAKE_FOLDER_DEADLINE_MS: u64 = 60_000;

/// Read the local folder Hyper-V keys and uploads stand in.
/// What:
///     `pub(crate) fn hyper_v_data_dir` reads the trimmed `MVM_HYPER_V_DATA_DIR` override,
///     else `<HOME>/.local/share/mvm/hyper-v`.
///     Its sibling is today's `hyperVDataDir`.
/// Why:
///     The machine private key and each upload scratch folder stand under this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hyperVDataDir() { const override = (process.env.MVM_HYPER_V_DATA_DIR ?? '').trim(); return override === '' ? join(DATA_DIR, 'hyper-v') : override; }
/// ```
pub(crate) fn hyper_v_data_dir(who: &WhoAsked) -> Option<String> {
    let override_text: &str = who
        .environment_text(HYPER_V_DATA_DIR_ENV)
        .unwrap_or_default();
    let trimmed: &str = trim_javascript(override_text);
    if !trimmed.is_empty() {
        return Some(trimmed.to_owned());
    }
    let home: &str = who.home().and_then(Path::to_str)?;
    if home.is_empty() {
        return Option::None;
    }
    return Some(
        Path::new(home)
            .join(".local")
            .join("share")
            .join("mvm")
            .join("hyper-v")
            .to_string_lossy()
            .into_owned(),
    );
}

/// Read the configured scp command.
/// What:
///     `pub(crate) fn host_scp_command` answers `scp` when the variable is empty,
///     or the parsed JSON array of non-empty words,
///     and nothing when the variable is malformed.
///     Its sibling is today's `hostScpCommand`.
/// Why:
///     A malformed variable hands the whole call over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostScpCommand() { const value = process.env.MVM_HOST_SCP_COMMAND ?? ''; return value === '' ? ['scp'] : parseToolCommand({ value, variable: 'MVM_HOST_SCP_COMMAND' }); }
/// ```
pub(crate) fn host_scp_command(who: &WhoAsked) -> Option<(String, Vec<String>)> {
    return command_from_variable_for(who, HOST_SCP_COMMAND_ENV, "scp");
}

/// Write one byte file to a path on the Windows host through a local upload scratch and scp.
/// What:
///     `pub(crate) fn write_host_binary` makes the remote folder with one PowerShell call,
///     copies a local scratch file over the kept connection with the configured scp command,
///     and removes the local scratch folder.
///     Its sibling is today's `writeHostBinary` and `uploadBaseFile`.
/// Why:
///     A script file travels to the host byte for byte without passing through a command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeHostBinary({ alias, bytes, path }) { ... }
/// ```
pub(crate) fn write_host_binary(
    host: &mut HostSsh,
    alias: &str,
    path: &str,
    bytes: &[u8],
    scp_command: &(String, Vec<String>),
) -> Result<(), String> {
    let folder: String = folder_of(path);
    let Some(data_text) = hyper_v_data_dir(&host.who) else {
        return Err(String::from("no home folder holds the Hyper-V data folder"));
    };
    let data_folder: PathBuf = PathBuf::from(data_text.as_str());
    let made_data: std::io::Result<()> = fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(data_folder.as_path());
    if made_data.is_err() {
        return Err(format!(
            "the Hyper-V data folder {} could not be made",
            data_text
        ));
    }
    let upload_folder: PathBuf = data_folder.join(format!("upload-{}", unique_token()));
    let made_upload: std::io::Result<()> = fs::create_dir_all(upload_folder.as_path());
    if made_upload.is_err() {
        return Err(format!(
            "the upload folder {} could not be made",
            upload_folder.to_string_lossy()
        ));
    }
    let result: Result<(), String> = upload_binary(
        host,
        alias,
        folder.as_str(),
        path,
        bytes,
        upload_folder.as_path(),
        scp_command,
    );
    let _ = fs::remove_dir_all(upload_folder.as_path());
    return result;
}

/// Write the file locally and copy it,
/// reporting today's failure sentences.
#[allow(clippy::too_many_arguments)]
fn upload_binary(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    path: &str,
    bytes: &[u8],
    upload_folder: &Path,
    scp_command: &(String, Vec<String>),
) -> Result<(), String> {
    let local_path: PathBuf = upload_folder.join("file.bin");
    if fs::write(local_path.as_path(), bytes).is_err() {
        return Err(format!(
            "the local upload file {} could not be written",
            local_path.to_string_lossy()
        ));
    }
    let script: String = format!(
        "New-Item -ItemType Directory -Force -Path {} | Out-Null",
        power_shell_quote(folder)
    );
    let made: Result<
        crate::starting_programs_and_ssh::ssh_to_a_host::HostCommandAnswer,
        HostError,
    > = run_on_host_power_shell(
        host,
        alias,
        script.as_str(),
        Option::None,
        MAKE_FOLDER_DEADLINE_MS,
    );
    let made_answer = match made {
        Ok(finished) => finished,
        Err(error) => return Err(error.message),
    };
    if made_answer.status != 0 {
        let detail: &str = trim_javascript(made_answer.stderr.as_str());
        return Err(format!(
            "making {folder} on host {alias} failed with status {}: {detail}",
            made_answer.status
        ));
    }
    let socket_folder_path = match socket_folder_for(&host.who) {
        SocketFolder::Ready {
            folder: socket_root,
        } => socket_root,
        SocketFolder::Refusal {
            message,
        } => return Err(message),
        SocketFolder::HandOver => {
            return Err(String::from(
                "no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path",
            ));
        }
    };
    let socket_file: PathBuf = socket_path_for(&host.who, alias, socket_folder_path.as_path());
    let socket: String = socket_file.to_string_lossy().into_owned();
    if !host_connection_stands(socket_file.as_path()) {
        let opened = open_host_connection(
            host,
            alias,
            socket_folder_path.as_path(),
            socket.as_str(),
            host.settings.command_timeout_ms,
        );
        if opened.timed_out || opened.status != Some(0) {
            let detail: &str = trim_javascript(opened.stderr.as_str());
            let status_text: String = match opened.status {
                Some(code) => code.to_string(),
                None => String::from("none"),
            };
            let detail_text: String = if detail.is_empty() {
                String::new()
            } else {
                format!(": {detail}")
            };
            return Err(format!(
                "copying the Hyper-V base to host {alias} failed with status {status_text}{detail_text}"
            ));
        }
    }
    let mut scp_args: Vec<String> = kept_only_options(socket.as_str());
    scp_args.push(String::from("-C"));
    scp_args.push(local_path.to_string_lossy().into_owned());
    scp_args.push(format!("{alias}:{}", path.replace('\\', "/")));
    let arg_texts: Vec<&str> = scp_args.iter().map(|word| return word.as_str()).collect();
    let uploaded: Result<ProgramAnswer, std::io::Error> = run_program_for(
        &host.who,
        scp_command.0.as_str(),
        scp_command.1.as_slice(),
        arg_texts.as_slice(),
        &[],
        Option::None,
        Some(UPLOAD_TIMEOUT_MS),
    );
    let answer: ProgramAnswer = match uploaded {
        Ok(finished) => finished,
        Err(start_error) => return Err(format!("{start_error}")),
    };
    let status_code: Option<i32> = answer.status;
    if status_code == Some(0) && !answer.timed_out {
        return Ok(());
    }
    let status_text: String = match status_code {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
    let detail: &str = trim_javascript(answer.stderr.as_str());
    let detail_text: String = if detail.is_empty() {
        String::new()
    } else {
        format!(": {detail}")
    };
    return Err(format!(
        "copying the Hyper-V base to host {alias} failed with status {status_text}{detail_text}"
    ));
}
