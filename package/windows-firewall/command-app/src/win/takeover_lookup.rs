//! What:
//!     Fixed install paths and the looked-up older-version state after a take-over failure.
//! Why:
//!     The take-over runner stays under the line limit while Windows' own folders and service lookup live here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serviceProgramPath(): string;
//! export function runsFromInstallFolder(folder: string | undefined): boolean;
//! export function lookUpOlderVersion(newFingerprint: FileFingerprint): OlderVersionState;
//! ```

/// What:
///     `crate::win::setup_system::{ ServiceProbe, service_probe, source_program_folder }`
///     read the running program folder and the installed service.
/// Why:
///     The lookup reads the service through Windows and never through a file an ordinary user writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceProbe, serviceProbe, sourceProgramFolder } from './setup_system.ts';
/// ```
use crate::win::setup_system::{
    ServiceProbe,
    service_probe,
    source_program_folder,
};
/// What:
///     `std::path::{ Path, PathBuf }` name program paths as borrowed and owned paths.
/// Why:
///     The fixed install paths are joined and compared as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `wfwc_rule_core::FileFingerprint` is the checked bytes of the new service program.
/// Why:
///     The lookup compares the running program file with those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::FileFingerprint;
/// What:
///     `wfwc_rule_core::screen::OlderVersionState` is the plain looked-up state the failure screen shows.
/// Why:
///     A failure screen says the older version runs again only when this lookup found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderVersionState } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::OlderVersionState;

/// What:
///     `SERVICE_PROGRAM_FILE` is the service program name inside the install folder.
/// Why:
///     Both the start path and the lookup name the same file.
const SERVICE_PROGRAM_FILE: &str = "wfwc-svc.exe";

/// What:
///     `service_program_path` returns the wfwc-svc.exe beside the raised wfwc.exe.
/// Why:
///     The raised part derives the path itself and never takes one from message data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceProgramPath(): string { return path.join(sourceProgramFolder(), 'wfwc-svc.exe'); }
/// ```
pub(super) fn service_program_path() -> Result<PathBuf, String> {
    // `source_program_folder` reads the folder holding this running wfwc.exe.
    let folder: PathBuf = source_program_folder()?;
    // `Ok(...)` wraps the fixed service program path beside wfwc.
    return Ok(folder.join(SERVICE_PROGRAM_FILE));
}

/// What:
///     `install_folder_path` returns the install folder inside Windows' own Program Files folder.
/// Why:
///     The raised part must not take the folder from a variable an ordinary person can set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installFolderPath(): string { return path.join(knownFolder('Program Files'), 'wfwc'); }
/// ```
fn install_folder_path() -> PathBuf {
    // `program_files_folder` asks Windows for Program Files without reading the environment.
    let base: PathBuf = match wfwc_windows_access::program_files_folder() {
        Ok(value) => value,
        Err(_) => return PathBuf::from(r"C:\Program Files").join("wfwc"),
    };
    return base.join("wfwc");
}

/// What:
///     `normalize_service_binary` reduces a service binary path to its executable text.
/// Why:
///     Quotes,
///     case and a long-path prefix must not change whether the old program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeServiceBinary(binary: string): string {
///   const trimmed = binary.trim();
///   const first = trimmed.startsWith('"') ? trimmed.slice(1).split('"')[0] : trimmed.split(/\s+/)[0];
///   return first.replace(/^\\\\\?\\/, '').replace(/\//g, '\\').toLowerCase();
/// }
/// ```
fn normalize_service_binary(binary: &str) -> String {
    // `.trim()` drops surrounding whitespace from the service configuration text.
    let trimmed: &str = binary.trim();
    // `match` strips one quoted program path or takes the unquoted program before its arguments.
    let first: &str = match trimmed.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(""),
        None => {
            // `lower` finds the `.exe` end without letter case assumptions.
            let lower: String = trimmed.to_ascii_lowercase();
            match lower.rfind(".exe") {
                Some(position) => &trimmed[..position + 4],
                None => trimmed.split_whitespace().next().unwrap_or(""),
            }
        }
    };
    // `.strip_prefix(...).unwrap_or(first)` drops the Windows long-path prefix when present.
    let plain: &str = first.strip_prefix(r"\\?\").unwrap_or(first);
    // `.replace(...)` turns slashes and `.to_ascii_lowercase` compares without letter case.
    return plain.replace('/', "\\").to_ascii_lowercase();
}

/// What:
///     `runs_from_install_folder` says whether the raised wfwc runs inside the fixed install folder.
/// Why:
///     A resumed take-over from that folder must be allowed to rename the program it holds open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runsFromInstallFolder(folder: string | undefined): boolean {
///   return folder !== undefined && normalizeFolder(folder) === normalizeFolder('C:\\Program Files\\wfwc');
/// }
/// ```
pub(super) fn runs_from_install_folder(folder: Option<&Path>) -> bool {
    // `Some(parent)` gives the folder holding the service program.
    let Some(parent) = folder else {
        return false;
    };
    // `normalize_folder` lowercases slashes and drops a trailing separator.
    let actual: String = parent
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    // `expected` is the Windows install folder in the same normalized form.
    let expected: String = install_folder_path()
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    return actual == expected;
}

/// What:
///     `look_up_older_version` reads the installed service and its program to see if the older one runs.
/// Why:
///     A failure screen says the older version runs again only after this lookup found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookUpOlderVersion(newFingerprint: FileFingerprint): OlderVersionState {
///   const probe = serviceProbe();
///   if (!probe.installed || !probe.running) return 'not_running';
///   const expected = normalizeServiceBinary(path.join(knownFolder('Program Files'), 'wfwc', 'wfwc-svc.exe'));
///   if (normalizeServiceBinary(probe.binaryPath) !== expected) return 'another_program';
///   const kept = path.join(knownFolder('Program Files'), 'wfwc', 'wfwc-svc.exe.older-wfwc');
///   if (fs.existsSync(kept)) return 'not_running';
///   const active = fingerprintFile(expectedPath);
///   if (active === newFingerprint) return 'not_running';
///   return 'running_again';
/// }
/// ```
pub(super) fn look_up_older_version(new_fingerprint: &FileFingerprint) -> OlderVersionState {
    // `service_probe` reads the installed wfwc service state and program path.
    let probe: ServiceProbe = service_probe();
    if !probe.installed || !probe.running {
        // `NotRunning` says the wfwc service is absent or stopped.
        return OlderVersionState::NotRunning;
    }
    // `install_folder_path` asks Windows for the folder both versions share.
    let folder: PathBuf = install_folder_path();
    // `join` builds the expected service program path inside that folder.
    let expected_path: PathBuf = folder.join(SERVICE_PROGRAM_FILE);
    // `normalize_service_binary` compares the configured and expected program paths.
    let expected: String = normalize_service_binary(expected_path.to_string_lossy().as_ref());
    if normalize_service_binary(probe.binary_path.as_str()) != expected {
        // `AnotherProgram` says the service runs a different executable.
        return OlderVersionState::AnotherProgram;
    }
    // `KEPT_OLDER_SUFFIX` names the backup the take-over kept of the old service program.
    let kept: PathBuf = folder.join(format!(
        "{SERVICE_PROGRAM_FILE}{}",
        wfwc_rule_core::KEPT_OLDER_SUFFIX
    ));
    if kept.exists() {
        // `NotRunning` says the old program was not put back fully.
        return OlderVersionState::NotRunning;
    }
    // `fingerprint_file` reads the running program file to compare it with the new program.
    return match wfwc_rule_core::fingerprint_file(expected_path.as_path()) {
        Ok(active) if active == *new_fingerprint => OlderVersionState::NotRunning,
        Ok(_) => OlderVersionState::RunningAgain,
        Err(_) => OlderVersionState::CouldNotCheck,
    };
}
