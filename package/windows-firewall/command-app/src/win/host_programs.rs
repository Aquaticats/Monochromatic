//! What:
//!     Reading program names and signatures,
//!     counting a folder's programs and finding a listener.
//! Why:
//!     These Windows reads stay out of the host's trait methods so each file stays small.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeProgram(path: WindowsPath): ProgramDescription
//! export function folderProgramCount(env: Environment, path: WindowsPath): Result<number, string>
//! export function listeningProgram(port: number): ProgramMatch | undefined
//! ```

/// What:
///     `crate::environment::{ Environment, ProgramDescription }` are the host trait and plain answer kinds.
/// Why:
///     Program reads return plain descriptions and slow folder searches show a screen.
use crate::environment::{
    Environment,
    ProgramDescription,
};
/// What:
///     `std::path::Path` borrows a filesystem path for Windows access calls.
/// Why:
///     Program names and signatures take ordinary path values.
use std::path::Path;
/// What:
///     `wfwc_rule_core::{ ProgramMatch, ProgramSource, WindowsPath }` are the shared program values.
/// Why:
///     Listening programs and folder searches fill these shared values.
use wfwc_rule_core::{
    ProgramMatch,
    ProgramSource,
    WindowsPath,
};
/// What:
///     `wfwc_windows_access::{ ListeningProtocol, listening_ports, product_name, program_files_in_folder, signature_company }`
///     read program names,
///     signatures,
///     listeners and folder programs.
/// Why:
///     Windows access lives in its own crate with its own Linux and Windows tests.
use wfwc_windows_access::{
    ListeningProtocol,
    listening_ports,
    product_name,
    program_files_in_folder,
    signature_company,
};

/// What:
///     `describe_program` reads one program file's product name and valid signer.
/// Why:
///     The stopped list and confirmations show a program's product name and signer.
pub(super) fn describe_program(path: &WindowsPath) -> ProgramDescription {
    let file: &Path = Path::new(path.as_str());
    let product: Option<String> = product_name(file).ok().flatten();
    let signer: Option<String> = signature_company(file).ok().flatten();
    return ProgramDescription {
        product_name: product,
        signer,
    };
}

/// What:
///     `folder_program_count` counts `.exe` programs under a folder and prints still searching when slow.
/// Why:
///     A large folder takes seconds and the person needs to know where it looks.
pub(super) fn folder_program_count(
    _env: &mut dyn Environment,
    path: &WindowsPath,
) -> Result<usize, String> {
    let folder: std::path::PathBuf = std::path::PathBuf::from(path.as_str());
    let (sender, receiver) = std::sync::mpsc::channel::<Result<usize, String>>();
    let _thread = std::thread::spawn(move || {
        let result = program_files_in_folder(folder.as_path())
            .map(|files| return files.len())
            .map_err(|error| return error.to_string());
        let _ = sender.send(result);
    });
    let first = receiver.recv_timeout(std::time::Duration::from_millis(1000));
    // `match` prints the still-searching screen only when the walk is slow and a terminal is there.
    match first {
        Ok(result) => return result,
        Err(_) => {
            if crate::win::console::is_terminal() {
                let screen = wfwc_rule_core::screen::still_searching_screen(path);
                let color: bool = crate::win::console::color_enabled();
                let text: String = wfwc_rule_core::screen::render_screen(
                    &screen,
                    wfwc_rule_core::screen::RenderOptions::new(
                        crate::win::console::terminal_width(),
                        color,
                    ),
                );
                crate::win::console::write_progress_line(text.trim_end_matches('\n'));
            }
            return receiver.recv().unwrap_or_else(|_| {
                return Err("the folder search ended without an answer".to_string());
            });
        }
    }
}

/// What:
///     `listening_program` finds the program waiting on one local TCP port.
/// Why:
///     Opening a port names the program that will receive visitors.
pub(super) fn listening_program(port: u16) -> Option<ProgramMatch> {
    let ports = listening_ports().ok()?;
    for listener in ports {
        if listener.port != port || listener.protocol != ListeningProtocol::Tcp {
            continue;
        }
        let path: WindowsPath = WindowsPath::new(listener.program.as_str());
        let details: ProgramDescription = describe_program(&path);
        // `Some(...)` wraps the waiting program for the open-port question.
        return Some(ProgramMatch {
            path,
            product_name: details.product_name,
            signer: details.signer,
            source: ProgramSource::Running,
            refused_count: 0,
            runs_many_services: false,
        });
    }
    return None;
}

/// What:
///     `firewall_report` reads the firewall state for the active networks.
/// Why:
///     Every command warns plainly when the firewall is off or policy overrules local rules.
pub(super) fn firewall_report() -> Result<crate::environment::FirewallReport, String> {
    let state =
        wfwc_windows_access::firewall_policy_state().map_err(|error| return error.to_string())?;
    let mut off: Vec<String> = Vec::new();
    if state.active_domain && !state.domain_enabled {
        off.push("your domain network".to_string());
    }
    if state.active_private && !state.private_enabled {
        off.push("your home network".to_string());
    }
    if state.active_public && !state.public_enabled {
        off.push("a public network".to_string());
    }
    return Ok(crate::environment::FirewallReport {
        off_networks: off,
        kept_off_by_policy: state.local_rules_overruled,
        outbound_allows_without_rule: state.outbound_allows_without_rule,
        local_rules_overruled: state.local_rules_overruled,
    });
}

/// What:
///     `find_program_on_path` finds a program by word in the PATH folders.
/// Why:
///     A typed word can be found the way a terminal finds it.
pub(super) fn find_program_on_path(word: &str) -> Option<wfwc_rule_core::ProgramMatch> {
    let path_value: std::ffi::OsString = std::env::var_os("PATH")?;
    let text: String = path_value.to_string_lossy().into_owned();
    for folder in text.split(';') {
        let clean: &str = folder.trim().trim_matches('"');
        if clean.is_empty() {
            continue;
        }
        let candidate: std::path::PathBuf = std::path::Path::new(clean).join(word);
        if candidate.is_file() {
            let path: WindowsPath = WindowsPath::new(candidate.to_string_lossy().as_ref());
            let details = crate::win::host_programs::describe_program(&path);
            return Some(ProgramMatch {
                path,
                product_name: details.product_name,
                signer: details.signer,
                source: wfwc_rule_core::ProgramSource::GivenPath,
                refused_count: 0,
                runs_many_services: false,
            });
        }
        if !word.contains('.') {
            let with_exe: std::path::PathBuf =
                std::path::Path::new(clean).join(format!("{word}.exe"));
            if with_exe.is_file() {
                let path: WindowsPath = WindowsPath::new(with_exe.to_string_lossy().as_ref());
                let details = crate::win::host_programs::describe_program(&path);
                return Some(ProgramMatch {
                    path,
                    product_name: details.product_name,
                    signer: details.signer,
                    source: wfwc_rule_core::ProgramSource::GivenPath,
                    refused_count: 0,
                    runs_many_services: false,
                });
            }
        }
    }
    return None;
}

/// What:
///     `folder_presence` says whether a decided folder is present,
///     missing or on an unplugged drive.
/// Why:
///     Doctor tells a missing folder from a drive that is not plugged in.
pub(super) fn folder_presence(
    path: &wfwc_rule_core::WindowsPath
) -> crate::environment::FolderPresence {
    if std::path::Path::new(path.as_str()).is_dir() {
        return crate::environment::FolderPresence::Present;
    }
    let text: &str = path.as_str();
    let drive_root: String = if text.len() >= 2 && text.as_bytes()[1] == b':' {
        format!("{}:\\", &text[..1])
    } else {
        "C:\\".to_string()
    };
    if std::path::Path::new(drive_root.as_str()).exists() {
        return crate::environment::FolderPresence::Missing;
    }
    return crate::environment::FolderPresence::DriveNotThere;
}

/// What:
///     `install_folder_protected` reads whether ordinary users can change the install folder.
/// Why:
///     Doctor reports a writable install folder as trouble.
pub(super) fn install_folder_protected() -> Result<bool, String> {
    let folder: WindowsPath = crate::win::setup::install_folder();
    if !std::path::Path::new(folder.as_str()).is_dir() {
        return Err("the install folder is not there".to_string());
    }
    let output = std::process::Command::new("icacls.exe")
        .arg(folder.as_str())
        .output()
        .map_err(|error| return format!("cannot read the folder permissions: {error}"))?;
    if !output.status.success() {
        return Err("cannot read the folder permissions".to_string());
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).to_string();
    for line in text.lines() {
        let lower: String = line.to_lowercase();
        if (lower.contains("users:")
            || lower.contains("everyone:")
            || lower.contains("authenticated users:"))
            && (line.contains("(F)") || line.contains("(M)") || line.contains("(W)"))
        {
            return Ok(false);
        }
    }
    return Ok(true);
}

/// What:
///     `show_still_searching` writes the progress line in place on a terminal.
/// Why:
///     A long folder search shows how many programs it found so far on one line.
pub(super) fn show_still_searching(found: u32) {
    if !crate::win::console::is_terminal() {
        return;
    }
    let screen = wfwc_rule_core::screen::still_searching_found_screen(found);
    let color: bool = crate::win::console::color_enabled();
    let text: String = wfwc_rule_core::screen::render_screen(
        &screen,
        wfwc_rule_core::screen::RenderOptions::new(crate::win::console::terminal_width(), color),
    );
    crate::win::console::write_progress_line(text.trim_end_matches('\n'));
}
