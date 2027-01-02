//! What:
//!     Reads a Windows machine's marker and ends one guest process after an interrupt.
//! Why:
//!     The exec command reads the credentials path once and stops a started process on an interrupt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/windows-machine-host.ts and windows-machine-guest-stop.ts
//! ```

/// Import the host binary upload.
use super::host_upload::write_host_binary;
/// Import the script builders.
use super::powershell_scripts::{
    host_path_child,
    windows_machine_child_path,
};
/// Import the guest script builders.
use super::windows_guest_scripts::{
    maker_identity_first_act_script,
    windows_guest_host_script,
    windows_machine_stop_script,
};
/// Import the shared host text reader.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostOs,
    read_host_text,
    remove_host_file,
};
/// Import the host caller,
/// command runner and unique name helper.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostSsh,
    run_on_host,
    unique_token,
};
/// Import JavaScript's own whitespace trim.
use monochromatic_javascript_text::trim_javascript;

/// Longest the stop script's host call may take,
/// copied from `STOP_SCRIPT_DEADLINE_MS` in `package/mvm/cli/src/backend/hyper-v/windows-machine-guest-stop.ts:20`.
const STOP_SCRIPT_DEADLINE_MS: u64 = 30_000;

/// The marker file of one Windows machine's attempt folder.
pub(crate) struct WindowsMarker {
    /// Base credentials file path on the Windows computer.
    pub(crate) credentials_path: String,
}

/// Read and check one Windows machine's marker file.
pub(crate) fn windows_machine_marker_of(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> Result<WindowsMarker, String> {
    let marker_path: String = windows_machine_child_path(folder, "windows-machine.json");
    let text: String = read_host_text(host, alias, HostOs::Windows, marker_path.as_str())?;
    let trimmed: &str = trim_javascript(text.as_str());
    if trimmed.is_empty() {
        return Err(format!(
            "Windows machine folder {folder} on host {alias} holds no {marker_path} marker"
        ));
    }
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(text.as_str());
    let Ok(value) = parsed else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    let Some(object) = value.as_object() else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    let computer_name: Option<&str> = object
        .get("computerName")
        .and_then(serde_json::Value::as_str);
    let credentials_path: Option<&str> = object
        .get("credentialsPath")
        .and_then(serde_json::Value::as_str);
    let Some(computer_text) = computer_name else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    let Some(credentials_text) = credentials_path else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    if computer_text.is_empty() || credentials_text.is_empty() {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    }
    return Ok(WindowsMarker {
        credentials_path: credentials_text.to_owned(),
    });
}

/// End one guest process after an interrupt and ignore a stop failure.
pub(crate) fn stop_windows_guest_process(
    host: &mut HostSsh,
    alias: &str,
    credentials_path: &str,
    folder: &str,
    machine_id: &str,
    pid: i64,
    scp_command: &(String, Vec<String>),
) {
    let script: String = windows_guest_host_script(
        credentials_path,
        windows_machine_stop_script(machine_id, pid).as_str(),
    );
    let script_path: String = host_path_child(
        folder,
        format!("mvm-machine-stop-{}.ps1", unique_token()).as_str(),
    );
    let content: String = format!(
        "$ProgressPreference = 'SilentlyContinue'\n{}\n{}",
        maker_identity_first_act_script(folder),
        script
    );
    let written = write_host_binary(
        host,
        alias,
        script_path.as_str(),
        content.as_bytes(),
        scp_command,
    );
    if written.is_ok() {
        let words: Vec<String> = vec![
            String::from("powershell"),
            String::from("-NoProfile"),
            String::from("-NonInteractive"),
            String::from("-ExecutionPolicy"),
            String::from("Bypass"),
            String::from("-File"),
            script_path.clone(),
        ];
        let _ = run_on_host(
            host,
            alias,
            words.as_slice(),
            Option::None,
            STOP_SCRIPT_DEADLINE_MS,
        );
    }
    let _ = remove_host_file(host, alias, HostOs::Windows, script_path.as_str());
}
