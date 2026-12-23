//! What:
//!     Reading program names and signatures,
//!     counting a folder's programs and reading what waits on a port.
//! Why:
//!     These Windows reads stay out of the host's trait methods so each file stays small.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeProgram(path: WindowsPath): ProgramDescription
//! export function folderProgramCount(env: Environment, path: WindowsPath): Result<number, string>
//! export function waitingProgram(port: number, protocol: PortProtocol): ReadAnswer<WaitingProgram>
//! ```

/// What:
///     `crate::environment::ReadAnswer` is a value,
///     a refusal or no answer from a waiting-program read.
/// Why:
///     A failed service read must not turn into "nothing waits".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer } from '../environment';
/// ```
use crate::environment::ReadAnswer;
/// What:
///     `crate::environment::{ Environment, ProgramDescription }` are the host trait and plain answer kinds.
/// Why:
///     Program reads return plain descriptions and slow folder searches show a screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ProgramDescription } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ProgramDescription,
};
/// What:
///     `crate::waiting_program::waiting_program_from_views` maps reply rows into the screen waiting value.
/// Why:
///     The Windows host and the Linux fake share one mapping decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitingProgramFromViews } from '../waiting_program';
/// ```
use crate::waiting_program::waiting_program_from_views;
/// What:
///     `std::path::Path` borrows a filesystem path for Windows access calls.
/// Why:
///     Program names and signatures take ordinary path values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// What:
///     `wfwc_rule_core::screen::WaitingProgram` is the screen value for what waits on a port.
/// Why:
///     The host returns that screen value to `wfwc open` and `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgram } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::screen::WaitingProgram;
/// What:
///     `wfwc_rule_core::{ PortProtocol, ProgramMatch, WindowsPath }` are the shared program and port values.
/// Why:
///     Listening programs and folder searches fill these shared values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PortProtocol, ProgramMatch, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PortProtocol,
    ProgramMatch,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ Reply, Request, WaitingProgramView }` are the service read request
///     and reply values and one waiting-program reply row.
/// Why:
///     Waiting programs are read from the service's system account over the read channel
///     and mapped from those rows into the screen waiting value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request, WaitingProgramView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
    WaitingProgramView,
};
/// What:
///     `wfwc_windows_access::{ ListeningProgram, ListeningProtocol, ListeningPort, listening_ports, product_name, program_files_in_folder, signature_company }`
///     read program names,
///     signatures,
///     listeners and folder programs.
/// Why:
///     The fallback when the service cannot answer still keeps unnamed listeners as waiting programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListeningPort, ListeningProtocol, listeningPorts, productName, programFilesInFolder, signatureCompany } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    ListeningPort,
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
    // What: `wfwc_rule_core::is_windows_itself(path)` checks the one classifier for `System`.
    // Why: Windows itself has no file to read a product name or signature from.
    if wfwc_rule_core::is_windows_itself(path) {
        return ProgramDescription {
            product_name: None,
            signer: None,
        };
    }
    let file: &Path = Path::new(path.as_str());
    let product: Option<String> = product_name(file).ok().flatten();
    let signer: Option<String> = signature_company(file).ok().flatten();
    return ProgramDescription {
        product_name: product,
        signer,
    };
}

/// What:
///     `program_real_path` resolves links in one program path to the real path Windows firewall rules name.
/// Why:
///     `mise` and `scoop` run programs through links,
///     so a rule of Windows names the target path while the person typed the link path.
pub(super) fn program_real_path(path: &WindowsPath) -> WindowsPath {
    // A path that cannot be followed,
    // like that of a deleted program,
    // is taken as it stands.
    return match wfwc_windows_access::real_path_text(path.as_str()) {
        Ok(real) => WindowsPath::new(real.as_str()),
        Err(_) => path.clone(),
    };
}

/// What:
///     `folder_programs` lists `.exe` programs under a folder with their found and real paths
///     and prints still searching when the walk is slow.
/// Why:
///     Rules name a program by its real path while screens and folder decisions use the found path.
pub(super) fn folder_programs(
    _env: &mut dyn Environment,
    path: &WindowsPath,
) -> Result<Vec<crate::environment::FolderProgram>, String> {
    let folder: std::path::PathBuf = std::path::PathBuf::from(path.as_str());
    let (sender, receiver) =
        std::sync::mpsc::channel::<Result<Vec<crate::environment::FolderProgram>, String>>();
    let _thread = std::thread::spawn(move || {
        let result = program_files_in_folder(folder.as_path())
            .map(|files| {
                let mut programs: Vec<crate::environment::FolderProgram> = Vec::new();
                for file in files {
                    programs.push(crate::environment::FolderProgram {
                        path: WindowsPath::new(file.found_path.to_string_lossy().as_ref()),
                        real_path: WindowsPath::new(file.real_path.to_string_lossy().as_ref()),
                    });
                }
                return programs;
            })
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
///     `what_a_folder_is` asks Windows where a folder really is and where Windows itself lies.
/// Why:
///     The question about a folder says when it leads somewhere else or has Windows in it.
///     What Windows does not tell is left out of the question.
pub(super) fn what_a_folder_is(path: &WindowsPath) -> wfwc_rule_core::screen::WhatAFolderIs {
    // `.ok()` turns an error into `None`, and then nothing is said about a link.
    let real: Option<WindowsPath> = wfwc_windows_access::real_path_text(path.as_str())
        .ok()
        .map(|text| return WindowsPath::new(text.as_str()));
    let windows_folder: Option<WindowsPath> = wfwc_windows_access::windows_folder()
        .map(|folder| return WindowsPath::new(&folder.to_string_lossy()));
    return wfwc_rule_core::screen::what_a_folder_is(path, real, windows_folder.as_ref());
}

/// What:
///     `waiting_program_locally` builds waiting-program rows from this process's own listener read.
/// Why:
///     A service that cannot answer still leaves a listener unnamed instead of nothing waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingProgramLocally(port: number, protocol: PortProtocol): ReadAnswer<WaitingProgram>
/// ```
fn waiting_program_locally(
    port: u16,
    protocol: PortProtocol,
) -> ReadAnswer<WaitingProgram> {
    // `match` turns a failed Windows listener read into a disagreement.
    let listeners: Vec<ListeningPort> = match listening_ports() {
        Ok(found) => found,
        Err(error) => {
            return ReadAnswer::Refused(format!("cannot read the listening ports: {error}"));
        }
    };
    // `Vec::new()` starts an empty list of reply rows built from the local listener read.
    let mut views: Vec<WaitingProgramView> = Vec::new();
    for listener in &listeners {
        let protocol_matches: bool = matches!(
            (listener.protocol, protocol),
            (ListeningProtocol::Tcp, PortProtocol::Tcp)
                | (ListeningProtocol::Udp, PortProtocol::Udp)
        );
        if listener.port != port || !protocol_matches {
            continue;
        }
        // `match` gives a named path as `Some(...)` and leaves unnamed rows without a path.
        let program: Option<WindowsPath> = match &listener.program {
            wfwc_windows_access::ListeningProgram::Named(path) => {
                // `disk_case_path` spells the listener path as Windows writes it on disk.
                let disk_text: String = wfwc_windows_access::disk_case_path(path.as_str());
                Some(WindowsPath::new(disk_text.as_str()))
            }
            _ => None,
        };
        views.push(WaitingProgramView {
            port: listener.port,
            program,
            services: listener.services.clone(),
        });
    }
    let waiting: WaitingProgram = waiting_program_from_views(views.as_slice(), &mut |path| {
        return describe_program(path);
    });
    return ReadAnswer::Value(waiting);
}

/// What:
///     `waiting_program` asks the service which program waits on one local port and protocol,
///     falling back to this process's own listener read.
/// Why:
///     The service runs as the system account and can name processes an ordinary user cannot open.
pub(super) fn waiting_program(
    port: u16,
    protocol: PortProtocol,
) -> ReadAnswer<WaitingProgram> {
    let request: Request = Request::ReadWaitingProgram {
        port,
        protocol,
    };
    // `match` uses the service reply and falls back when the read channel gave none.
    match crate::win::pipe_client::send_read(&request) {
        ReadAnswer::Value(Reply::WaitingProgram {
            listeners,
        }) => {
            let waiting: WaitingProgram =
                waiting_program_from_views(listeners.as_slice(), &mut |path| {
                    return describe_program(path);
                });
            return ReadAnswer::Value(waiting);
        }
        ReadAnswer::Value(Reply::Refused {
            reason,
        }) => return ReadAnswer::Refused(reason),
        ReadAnswer::Value(_) | ReadAnswer::Refused(_) | ReadAnswer::NoAnswer => {
            return waiting_program_locally(port, protocol);
        }
    }
}

/// What:
///     `firewall_report` reads the firewall state for all three profile kinds,
///     active or not.
/// Why:
///     Every command warns plainly when the firewall is off,
///     including for a network this PC joins later.
pub(super) fn firewall_report() -> Result<crate::environment::FirewallReport, String> {
    let state =
        wfwc_windows_access::firewall_policy_state().map_err(|error| return error.to_string())?;
    let domain_off: bool = !state.domain_enabled;
    let private_off: bool = !state.private_enabled;
    let public_off: bool = !state.public_enabled;
    let all_networks_off: bool =
        crate::firewall_network_text::all_networks_off(domain_off, private_off, public_off);
    let mut off: Vec<String> = Vec::new();
    if let Some(text) =
        crate::firewall_network_text::profile_phrase(domain_off, private_off, public_off)
    {
        off.push(text);
    }
    let active_network_off: bool = crate::firewall_network_text::any_active_off(
        state.active_domain,
        state.active_private,
        state.active_public,
        domain_off,
        private_off,
        public_off,
    );
    return Ok(crate::environment::FirewallReport {
        off_networks: off,
        all_networks_off,
        active_network_off,
        kept_off_by_policy: state.local_rules_overruled,
        outbound_allows_without_rule: state.outbound_allows_without_rule,
        local_rules_overruled: state.local_rules_overruled,
        this_network: crate::firewall_network_text::this_network(
            state.active_domain,
            state.active_private,
            state.active_public,
        ),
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
            // `disk_case_path` spells the found program path as Windows writes it on disk.
            let disk_text: String =
                wfwc_windows_access::disk_case_path(candidate.to_string_lossy().as_ref());
            let path: WindowsPath = WindowsPath::new(disk_text.as_str());
            let details = crate::win::host_programs::describe_program(&path);
            // What: `is_shared_service_host(&path)` checks the one classifier for `svchost.exe`.
            // Why: The flag is read before the owned path moves into the program match.
            let runs_many_services: bool = wfwc_rule_core::is_shared_service_host(&path);
            return Some(ProgramMatch {
                path,
                product_name: details.product_name,
                signer: details.signer,
                source: wfwc_rule_core::ProgramSource::GivenPath,
                refused_count: 0,
                runs_many_services,
            });
        }
        if !word.contains('.') {
            let with_exe: std::path::PathBuf =
                std::path::Path::new(clean).join(format!("{word}.exe"));
            if with_exe.is_file() {
                // `disk_case_path` spells the found program path as Windows writes it on disk.
                let disk_text: String =
                    wfwc_windows_access::disk_case_path(with_exe.to_string_lossy().as_ref());
                let path: WindowsPath = WindowsPath::new(disk_text.as_str());
                let details = crate::win::host_programs::describe_program(&path);
                // What: `is_shared_service_host(&path)` checks the one classifier for `svchost.exe`.
                // Why: The flag is read before the owned path moves into the program match.
                let runs_many_services: bool = wfwc_rule_core::is_shared_service_host(&path);
                return Some(ProgramMatch {
                    path,
                    product_name: details.product_name,
                    signer: details.signer,
                    source: wfwc_rule_core::ProgramSource::GivenPath,
                    refused_count: 0,
                    runs_many_services,
                });
            }
        }
    }
    return None;
}

/// What:
///     `place_presence` says whether a decided program or folder is present,
///     missing or on an unplugged drive.
/// Why:
///     Doctor tells what is gone from a drive that is not plugged in.
pub(super) fn place_presence(
    path: &wfwc_rule_core::WindowsPath
) -> crate::environment::PlacePresence {
    if std::path::Path::new(path.as_str()).exists() {
        return crate::environment::PlacePresence::Present;
    }
    let text: &str = path.as_str();
    let drive_root: String = if text.len() >= 2 && text.as_bytes()[1] == b':' {
        format!("{}:\\", &text[..1])
    } else {
        "C:\\".to_string()
    };
    if std::path::Path::new(drive_root.as_str()).exists() {
        return crate::environment::PlacePresence::Missing;
    }
    return crate::environment::PlacePresence::DriveNotThere;
}

/// What:
///     `install_folder_protected` reads whether ordinary users can change the install folder.
/// Why:
///     Doctor reports a writable install folder as trouble.
pub(super) fn install_folder_protected() -> Result<bool, String> {
    let folder: WindowsPath = crate::win::setup::install_folder();
    // What: Inspect the folder's kind and rights through the one shared Windows reader.
    // Why: Doctor and the service must judge whether others can change programs the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state: FolderState = inspectFolderState(folder);
    // ```
    let state: wfwc_windows_access::FolderState = wfwc_windows_access::inspect_folder_state(
        std::path::Path::new(folder.as_str()),
    )
    .map_err(|error| {
        return wfwc_rule_core::folder_permission_text::cannot_read_folder_permissions(
            error.message(),
        );
    })?;
    // What: Judge the folder state with the shared program-folder decision.
    // Why: A link, file or missing folder is not a trusted install folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (state.kind) { ... }
    // ```
    match state {
        wfwc_windows_access::FolderState::Link => {
            return Ok(false);
        }
        wfwc_windows_access::FolderState::Missing | wfwc_windows_access::FolderState::NotFolder => {
            return Err(
                wfwc_rule_core::folder_permission_text::install_folder_not_there().to_string(),
            );
        }
        wfwc_windows_access::FolderState::Directory(rights) => {
            return Ok(wfwc_windows_access::program_folder_is_safe(&rights));
        }
    }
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
