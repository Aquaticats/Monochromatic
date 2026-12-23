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
    path_text::plain_path_text,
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
) -> Result<Option<String>, String> {
    let metadata: std::fs::Metadata = std::fs::metadata(path.as_str()).map_err(|error| {
        return AccessError::io("reading file metadata", &error).to_string();
    })?;
    let size: u64 = metadata.len();
    let modified: i64 = modified_seconds(&metadata);
    if let Some(signer) = core.cached_signature(path, size, modified) {
        return Ok(signer);
    }
    let signer: Option<String> =
        signature_company(Path::new(path.as_str())).map_err(|error| return error.to_string())?;
    core.store_signature(path, size, modified, signer.clone());
    return Ok(signer);
}

/// What:
///     `real_path_text` resolves links and returns the ordinary Win32 path text.
/// Why:
///     A Windows firewall rule must name the real path without the `\\?\` prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realPathText(path: string): string { return plainPathText(fs.realpathSync.native(path)); }
/// ```
pub fn real_path_text(path: &str) -> Result<String, String> {
    let canonical: std::path::PathBuf = std::fs::canonicalize(path)
        .map_err(|error| return format!("cannot resolve {}: {error}", path))?;
    let text: String = canonical.to_string_lossy().into_owned();
    return Ok(plain_path_text(&text));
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
    let (files, _checked): (Vec<PresentFile>, Vec<WindowsPath>) =
        present_files_for_folder_checked(core, folder)?;
    return Ok(files);
}

/// What:
///     `present_files_for_folder_checked` scans one folder,
///     reads signatures only where an answer depends on them,
///     and returns the paths that were looked at and found unsigned.
/// Why:
///     An unchecked file must not look the same as a file checked and found unsigned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFilesForFolderChecked(core: ServiceCore, folder: WindowsPath): [PresentFile[], WindowsPath[]]
/// ```
pub fn present_files_for_folder_checked(
    core: &mut ServiceCore,
    folder: &WindowsPath,
) -> Result<(Vec<PresentFile>, Vec<WindowsPath>), String> {
    return present_files_for_folder_with_progress(
        core,
        folder,
        |_found| {},
        &AtomicBool::new(false),
    );
}

/// What:
///     `present_files_for_folder_with_progress` scans one folder with progress and cancellation,
///     returning the files and the paths checked and found unsigned.
/// Why:
///     The initial folder scan runs off the state thread and reports found programs while it works.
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
    let scanned = crate::win::runtime_scan::scan_folder_with_progress(
        Path::new(folder.as_str()),
        on_progress,
        cancelled,
    )?;
    if cancelled.load(Ordering::SeqCst) {
        return Ok((Vec::new(), Vec::new()));
    }
    let mut files: Vec<PresentFile> = Vec::new();
    let mut checked_unsigned: Vec<WindowsPath> = Vec::new();
    for item in scanned {
        let found_text: String = item.found_path.to_string_lossy().into_owned();
        let real_text: String = item.real_path.to_string_lossy().into_owned();
        let path: WindowsPath = WindowsPath::new(&found_text);
        let mut signer: Option<String> = None;
        if core.signature_might_be_needed(&path)
            && let Ok(metadata) = std::fs::metadata(&item.found_path)
        {
            let size: u64 = metadata.len();
            let modified: i64 = modified_seconds(&metadata);
            if let Some(cached) = core.cached_signature(&path, size, modified) {
                if cached.is_none() {
                    checked_unsigned.push(path.clone());
                }
                signer = cached;
            } else if let Ok(read) = signature_company(&item.found_path) {
                if read.is_none() {
                    checked_unsigned.push(path.clone());
                }
                signer = read;
                core.store_signature(&path, size, modified, signer.clone());
            }
        }
        files.push(PresentFile {
            path,
            real_path: WindowsPath::new(&plain_path_text(&real_text)),
            signer,
        });
    }
    return Ok((files, checked_unsigned));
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
            let metadata = match std::fs::metadata(path.as_str()) {
                Ok(metadata) if metadata.is_file() => metadata,
                Ok(_) => return Ok((ObservedTarget::Missing, None)),
                Err(_) => return Ok((ObservedTarget::Missing, None)),
            };
            let signer: Option<String> = signer_with_cache(core, path)?;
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
            let (files, _checked_unsigned): (Vec<PresentFile>, Vec<WindowsPath>) =
                present_files_for_folder_with_progress(core, path, &mut on_progress, cancelled)?;
            return Ok((ObservedTarget::Folder, Some(files)));
        }
        SeenTarget::Port {
            ..
        } => {
            on_progress(0);
            return Ok((ObservedTarget::Port, None));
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
    let signer: Option<String> = if exact_rule || core.signature_might_be_needed(&path) {
        signer_with_cache(core, &path).ok().flatten()
    } else {
        core.signer_for_present(&path)
    };
    let real: String = real_path_text(path.as_str()).ok()?;
    return Some(PresentFile {
        path,
        real_path: WindowsPath::new(&real),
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
