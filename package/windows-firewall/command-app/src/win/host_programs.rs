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
    env: &mut dyn Environment,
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
