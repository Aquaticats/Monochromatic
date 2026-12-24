//! What:
//!     Filesystem and clock observations the service runtime passes into the pure decision core.
//! Why:
//!     Everything that touches Windows stays here,
//!     so the decisions keep every branch testable on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function signerWithCache(core: ServiceCore, path: WindowsPath): string | null
//! export function presentFilesForFolder(core: ServiceCore, folder: WindowsPath): PresentFile[]
//! export function observeTarget(core: ServiceCore, seen: SeenTarget): [ObservedTarget, PresentFile[] | null]
//! export function nowLocalDay(): string
//! ```

/// What:
///     `crate::popup_types::PopupFileStamp` records a program file's real path,
///     size,
///     modification time and checked signer.
/// Why:
///     The pop-up question and its answer compare the same plain file stamp,
///     and this file observes it along with every other target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupFileStamp } from '../popup_types';
/// ```
use crate::popup_types::PopupFileStamp;
/// What:
///     `std::path::Path` borrows a platform filesystem path for the Windows access calls.
/// Why:
///     The Windows access helpers take paths as ordinary `Path` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// What:
///     `std::sync::atomic::AtomicBool` carries the client-left cancellation flag.
/// Why:
///     A scan stops before changing anything when its client left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared cancellation flag.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
///     `std::time::UNIX_EPOCH` is the reference point for a file's modification time.
/// Why:
///     The signature cache compares modification time in Unix seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date epoch for file timestamps.
/// ```
use std::time::UNIX_EPOCH;

/// What:
///     `wfwc_rule_core::is_windows_itself` recognizes `System`,
///     which has no file path or signature.
/// Why:
///     Observation and signature reads skip file lookups for Windows itself and say so through this one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::is_windows_itself;
/// What:
///     `wfwc_rule_core::{ PresentFile, WindowsPath }` are the scanned file rows passed to decisions.
/// Why:
///     Folder scans and program updates turn filesystem files into these plain records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Signature,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::SeenTarget` is the fact a changing request says the person saw.
/// Why:
///     The runtime observes the same target moments before the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeenTarget } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::SeenTarget;
/// What:
///     `wfwc_windows_access::{ AccessError, plain_path_text, program_files_in_folder, signature_company }`
///     walk folders,
///     read signatures and turn file paths into plain firewall path text.
/// Why:
///     The runtime uses the crate's tested Windows wrappers instead of another copy of Win32 calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    AccessError,
    FolderWalk,
    path_text::plain_path_text,
    program_files_at_places,
    program_files_in_folder_report,
    signature_company,
};
/// What:
///     `windows::Win32::System::SystemInformation::{ GetLocalTime, SYSTEMTIME }` reads the local date.
/// Why:
///     The stopped list resets when the PC's local calendar day changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new Date()` local date parts.
/// ```
use windows::Win32::Foundation::SYSTEMTIME;
/// What:
///     `windows::Win32::System::SystemInformation::GetLocalTime` reads the PC's local wall clock time.
/// Why:
///     The stopped list day and the midnight query window use local time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new Date()` local clock parts.
/// ```
use windows::Win32::System::SystemInformation::GetLocalTime;

/// What:
///     `crate::changes::ObservedTarget` is what the runtime saw for a change target.
/// Why:
///     The pure change handler compares it with the seen fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObservedTarget } from '../changes';
/// ```
use crate::changes_types::ObservedTarget;
/// What:
///     `crate::core::ServiceCore` owns the signature cache and present files.
/// Why:
///     Observations update the cache and reply from the same decision state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;

/// What:
///     `modified_seconds` reads one file's modification time as signed Unix seconds.
/// Why:
///     The signature cache invalidates when size or this time changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modifiedSeconds(metadata: Stats): number { return Math.floor(metadata.mtimeMs / 1000); }
/// ```
pub fn modified_seconds(metadata: &std::fs::Metadata) -> i64 {
    return match metadata.modified() {
        Ok(time) => match time.duration_since(UNIX_EPOCH) {
            Ok(duration) => i64::try_from(duration.as_secs()).unwrap_or(i64::MAX),
            Err(_) => 0,
        },
        Err(_) => 0,
    };
}

/// What:
///     `signer_with_cache` returns a file's signer,
///     reading it only when its cached stamp changed.
/// Why:
///     Signatures cost reading the whole file,
///     so unchanged files use the remembered value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signerWithCache(core: ServiceCore, path: WindowsPath): string | null
/// ```
pub fn signer_with_cache(
    core: &mut ServiceCore,
    path: &WindowsPath,
) -> Result<Signature, String> {
    // What: `is_windows_itself(path)` checks the one classifier for `System`.
    // Why: Windows itself has no file to read a signature from and is treated as unsigned.
    if is_windows_itself(path) {
        return Ok(Signature::Unsigned);
    }
    let metadata: std::fs::Metadata = std::fs::metadata(path.as_str()).map_err(|error| {
        return AccessError::io("reading file metadata", &error).to_string();
    })?;
    let size: u64 = metadata.len();
    let modified: i64 = modified_seconds(&metadata);
    if let Some(signature) = core.cached_signature(path, size, modified) {
        return Ok(signature);
    }
    let read: Option<String> =
        signature_company(Path::new(path.as_str())).map_err(|error| return error.to_string())?;
    let signature: Signature = match read {
        Some(company) => Signature::Signed {
            company,
        },
        None => Signature::Unsigned,
    };
    core.store_signature(path, size, modified, signature.clone());
    return Ok(signature);
}

/// What:
///     `real_path_text` resolves links and returns the ordinary Win32 path text.
/// Why:
///     A Windows firewall rule must name the real path without the `\\?\` prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realPathText(path: string): string // throws with the path in the message
/// ```
pub fn real_path_text(path: &str) -> Result<String, String> {
    return wfwc_windows_access::real_path_text(path)
        .map_err(|error| return format!("cannot resolve {path}: {error}"));
}

/// What:
///     `present_files_for_folder` scans one folder and reads signatures only for files that could need one.
/// Why:
///     Folder answers and update-following need the files found now with signers only where they decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFilesForFolder(core: ServiceCore, folder: WindowsPath): PresentFile[]
/// ```
pub fn present_files_for_folder(
    core: &mut ServiceCore,
    folder: &WindowsPath,
) -> Result<Vec<PresentFile>, String> {
    let (files, _unreadable): (Vec<PresentFile>, Vec<WindowsPath>) =
        present_files_for_folder_with_progress(core, folder, |_found| {}, &AtomicBool::new(false))?;
    return Ok(files);
}

/// What:
///     `present_files_for_folder_with_progress` scans one folder with progress and cancellation,
///     returning files with their signature state and the subfolders that could not be read.
/// Why:
///     The one folder search reports found programs and unreadable parts while it works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFilesForFolderWithProgress(core, folder, onProgress, cancelled): [PresentFile[], WindowsPath[]]
/// ```
pub fn present_files_for_folder_with_progress(
    core: &mut ServiceCore,
    folder: &WindowsPath,
    on_progress: impl FnMut(u32),
    cancelled: &AtomicBool,
) -> Result<(Vec<PresentFile>, Vec<WindowsPath>), String> {
    let report = program_files_in_folder_report(Path::new(folder.as_str()), on_progress, &|| {
        return cancelled.load(Ordering::SeqCst);
    })
    .map_err(|error| return error.to_string())?;
    if cancelled.load(Ordering::SeqCst) || report.cancelled {
        return Ok((Vec::new(), Vec::new()));
    }
    return Ok(present_files_from(core, report));
}

/// What:
///     `present_files_at_places` looks at some places in `folder` in the same way as at all of it.
/// Why:
///     After a change only the changed places are looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFilesAtPlaces(core, folder: WindowsPath, places: WindowsPath[]): [PresentFile[], WindowsPath[]]
/// ```
pub(crate) fn present_files_at_places<'a>(
    core: &mut ServiceCore,
    folder: &WindowsPath,
    places: impl Iterator<Item = &'a WindowsPath>,
) -> Result<(Vec<PresentFile>, Vec<WindowsPath>), String> {
    let paths: Vec<std::path::PathBuf> = places
        .map(|place| return std::path::PathBuf::from(place.as_str()))
        .collect();
    let report: FolderWalk = program_files_at_places(Path::new(folder.as_str()), paths.as_slice())
        .map_err(|error| return error.to_string())?;
    return Ok(present_files_from(core, report));
}

/// What:
///     `present_files_from` adds to each found program what is known about its maker,
///     and turns the paths into those of Windows.
/// Why:
///     A search of a whole folder and a look at some places end in the same rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFilesFrom(core: ServiceCore, report: FolderWalk): [PresentFile[], WindowsPath[]]
/// ```
fn present_files_from(
    core: &mut ServiceCore,
    report: FolderWalk,
) -> (Vec<PresentFile>, Vec<WindowsPath>) {
    let mut files: Vec<PresentFile> = Vec::new();
    for item in report.files {
        let found_text: String = item.found_path.to_string_lossy().into_owned();
        let real_text: String = item.real_path.to_string_lossy().into_owned();
        let path: WindowsPath = WindowsPath::new(&found_text);
        let signature: Signature = if core.signature_might_be_needed(&path) {
            signer_with_cache(core, &path).unwrap_or(Signature::Unsigned)
        } else {
            Signature::Unchecked
        };
        files.push(PresentFile {
            path,
            real_path: WindowsPath::new(&plain_path_text(&real_text)),
            signer: signature,
        });
    }
    let unreadable: Vec<WindowsPath> = report
        .unreadable
        .into_iter()
        .map(|path| return WindowsPath::new(&plain_path_text(path.to_string_lossy().as_ref())))
        .collect();
    return (files, unreadable);
}

/// What:
///     `observe_target` reads what is at a change target's path now,
///     including its signer for a program.
/// Why:
///     A change acts only when the thing the person saw still matches this observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeTarget(core: ServiceCore, seen: SeenTarget): [ObservedTarget, PresentFile[] | null]
/// ```
pub fn observe_target(
    core: &mut ServiceCore,
    seen: &SeenTarget,
) -> Result<(ObservedTarget, Option<Vec<PresentFile>>), String> {
    return observe_target_with_progress(core, seen, |_found| {}, &AtomicBool::new(false));
}

/// What:
///     `observe_target_with_progress` observes a change target with progress and cancellation.
/// Why:
///     Slow folder searches and signature reads run off the state thread and report found programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeTargetWithProgress(core, seen, onProgress, cancelled): [ObservedTarget, PresentFile[] | null]
/// ```
pub fn observe_target_with_progress(
    core: &mut ServiceCore,
    seen: &SeenTarget,
    mut on_progress: impl FnMut(u32),
    cancelled: &AtomicBool,
) -> Result<(ObservedTarget, Option<Vec<PresentFile>>), String> {
    match seen {
        SeenTarget::Program {
            path,
            ..
        } => {
            on_progress(0);
            // What: `is_windows_itself(path)` checks the one classifier for `System`.
            // Why: Windows itself is observed as no file, with no path lookup and no signature read.
            if is_windows_itself(path) {
                return Ok((ObservedTarget::WindowsItself, None));
            }
            let metadata = match std::fs::metadata(path.as_str()) {
                Ok(metadata) if metadata.is_file() => metadata,
                Ok(_) => return Ok((ObservedTarget::Missing, None)),
                Err(_) => return Ok((ObservedTarget::Missing, None)),
            };
            let signature: Signature = signer_with_cache(core, path)?;
            let signer: Option<String> = signature
                .company()
                .map(|company| return company.to_string());
            let real: String = real_path_text(path.as_str())?;
            let observed: ObservedTarget = ObservedTarget::File {
                real_path: WindowsPath::new(&real),
                signer,
                size: metadata.len(),
                modified_seconds: modified_seconds(&metadata),
            };
            return Ok((observed, None));
        }
        SeenTarget::Folder {
            path,
        } => {
            let is_folder: bool = std::fs::metadata(path.as_str())
                .map(|metadata| return metadata.is_dir())
                .unwrap_or(false);
            if !is_folder {
                return Ok((ObservedTarget::Missing, None));
            }
            let (files, unreadable): (Vec<PresentFile>, Vec<WindowsPath>) =
                present_files_for_folder_with_progress(core, path, &mut on_progress, cancelled)?;
            return Ok((
                ObservedTarget::Folder {
                    unreadable,
                },
                Some(files),
            ));
        }
        SeenTarget::Port {
            port,
            protocol,
        } => {
            on_progress(0);
            let listeners: Vec<wfwc_rule_core::WindowsPath> =
                match wfwc_windows_access::listening_ports() {
                    Ok(ports) => {
                        let mut found: Vec<wfwc_rule_core::WindowsPath> = Vec::new();
                        for item in ports {
                            let protocol_matches: bool = matches!(
                                (item.protocol, protocol),
                                (
                                    wfwc_windows_access::ListeningProtocol::Tcp,
                                    wfwc_rule_core::PortProtocol::Tcp
                                ) | (
                                    wfwc_windows_access::ListeningProtocol::Udp,
                                    wfwc_rule_core::PortProtocol::Udp
                                )
                            );
                            // `match` takes only a named program path;
                            // an unnamed or system listener has no path for a conflict check.
                            if item.port == *port
                                && protocol_matches
                                && let wfwc_windows_access::ListeningProgram::Named(path) =
                                    &item.program
                                && !found.iter().any(|known| {
                                    return known.as_str().eq_ignore_ascii_case(path.as_str());
                                })
                            {
                                found.push(wfwc_rule_core::WindowsPath::new(path.as_str()));
                            }
                        }
                        found
                    }
                    Err(_) => Vec::new(),
                };
            return Ok((
                ObservedTarget::Port {
                    listeners,
                },
                None,
            ));
        }
    }
}

/// What:
///     `refusal_present_file` builds a present-file row for a refused program whose rule could depend on its signer.
/// Why:
///     A refusal from a new version folder must be matched against the answer's update rule before it is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalPresentFile(core: ServiceCore, program: string): PresentFile | null
/// ```
pub fn refusal_present_file(
    core: &mut ServiceCore,
    program: &str,
) -> Option<PresentFile> {
    let path: WindowsPath = WindowsPath::new(program);
    // What: `is_windows_itself(&path)` checks the one classifier for `System`.
    // Why: A refusal of Windows itself has no file to read; its answer adds the present row.
    if is_windows_itself(&path) {
        return None;
    }
    let exact_rule: bool = core.data.rules.iter().any(|rule| {
        return matches!(&rule.target, wfwc_rule_core::Target::Program { path: stored, .. } if *stored == path);
    });
    if !exact_rule && !core.signature_might_be_needed(&path) {
        return None;
    }
    let metadata: std::fs::Metadata = std::fs::metadata(path.as_str()).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let signature: Signature = if exact_rule || core.signature_might_be_needed(&path) {
        signer_with_cache(core, &path).unwrap_or(Signature::Unsigned)
    } else {
        Signature::Unchecked
    };
    let real: String = real_path_text(path.as_str()).ok()?;
    return Some(PresentFile {
        path,
        real_path: WindowsPath::new(&real),
        signer: signature,
    });
}

/// What:
///     `observe_popup_file` reads the asked program's path,
///     size,
///     time and service-checked signer from one worker's core clone.
/// Why:
///     The file is looked at again before an answer is applied and its signer never comes from the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observePopupFile(core: ServiceCore, path: WindowsPath): PopupFileStamp
/// ```
pub(crate) fn observe_popup_file(
    core: &mut ServiceCore,
    path: &WindowsPath,
) -> Result<PopupFileStamp, String> {
    // What: `is_windows_itself(path)` checks the one classifier for `System`.
    // Why: Windows itself never gets a window,
    //      so its file must not be read as if it had one.
    if is_windows_itself(path) {
        return Err("Windows itself never gets a pop-up question".to_string());
    }
    let metadata: std::fs::Metadata = std::fs::metadata(path.as_str()).map_err(|error| {
        return format!("cannot read the program file {}: {error}", path.as_str());
    })?;
    if !metadata.is_file() {
        return Err(format!("the program {} is no longer a file", path.as_str()));
    }
    let real_text: String = real_path_text(path.as_str())?;
    let signature = signer_with_cache(core, path)?;
    let signer: Option<String> = signature
        .company()
        .map(|company| return company.to_string());
    return Ok(PopupFileStamp {
        real_path: WindowsPath::new(real_text.as_str()),
        size: metadata.len(),
        modified_seconds: modified_seconds(&metadata),
        signer,
    });
}

/// What:
///     `now_local_day` returns the PC's local calendar day as `YYYY-MM-DD`.
/// Why:
///     The stopped list covers today in the PC's own time zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowLocalDay(): string
/// ```
pub fn now_local_day() -> String {
    // SAFETY: GetLocalTime fills the stack value and needs no handle.
    let time: SYSTEMTIME = unsafe { GetLocalTime() };
    return format!("{:04}-{:02}-{:02}", time.wYear, time.wMonth, time.wDay);
}

/// What:
///     `seconds_since_local_midnight` returns how many seconds of today already passed locally.
/// Why:
///     Recent refused connections are read back only to the start of today's stopped list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondsSinceLocalMidnight(): number
/// ```
pub fn seconds_since_local_midnight() -> u64 {
    // SAFETY: GetLocalTime fills the stack value and needs no handle.
    let time: SYSTEMTIME = unsafe { GetLocalTime() };
    let hours: u64 = u64::from(time.wHour);
    let minutes: u64 = u64::from(time.wMinute);
    let seconds: u64 = u64::from(time.wSecond);
    return hours.saturating_mul(3600) + minutes.saturating_mul(60) + seconds;
}
