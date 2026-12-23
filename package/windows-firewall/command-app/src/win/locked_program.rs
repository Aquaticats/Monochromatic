//! What:
//!     Opening one service program so no other program can replace it while the raised part runs it.
//! Why:
//!     A same-person program must not swap wfwc-svc.exe between the console's check and the raised start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function openLockedProgram(path: string, expected: FileFingerprint): LockOutcome
//! ```

/// What:
///     `std::fs::File` keeps the opened program handle alive for reading and as a lock.
/// Why:
///     An open handle shared for reading only stops Windows from writing,
///     deleting or renaming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import fs from 'node:fs';
/// ```
use std::fs::File;
/// What:
///     `std::io::Read` reads the program bytes into a buffer for hashing.
/// Why:
///     The fingerprint is computed over the same locked handle bytes the child will run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.readFileSync`.
/// ```
use std::io::Read;
/// What:
///     `std::os::windows::io::FromRawHandle` takes ownership of a Win32 file handle as `File`.
/// Why:
///     `CreateFileW` returns the lock-capable handle the Windows way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native handle helper.
/// ```
use std::os::windows::io::{
    FromRawHandle,
    RawHandle,
};
/// What:
///     `std::path::{ Path, PathBuf }` name the program file as borrowed and owned paths.
/// Why:
///     The opened program's path is kept for starting it while its handle stays open.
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
///     `wfwc_rule_core::{ FileFingerprint, fingerprint_bytes }` are the expected bytes and hashing helper.
/// Why:
///     The locked file's bytes are compared with the fingerprint the console sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, fingerprintBytes } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    fingerprint_bytes,
};
/// What:
///     `windows::Win32::Foundation::GENERIC_READ` asks for reading bytes only.
/// Why:
///     The raised part hashes the program and never changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 Foundation.
/// ```
use windows::Win32::Foundation::GENERIC_READ;
/// What:
///     `windows::Win32::Storage::FileSystem::{ CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE,
///     FILE_SHARE_READ, OPEN_EXISTING }` open the program file with read and delete sharing.
/// Why:
///     `FILE_SHARE_DELETE` lets cleanup remove the file while `FILE_SHARE_READ` keeps any other
///     program from writing to or replacing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 Storage FileSystem.
/// ```
use windows::Win32::Storage::FileSystem::{
    CreateFileW,
    FILE_ATTRIBUTE_NORMAL,
    FILE_SHARE_DELETE,
    FILE_SHARE_READ,
    OPEN_EXISTING,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the wide file name.
/// Why:
///     `CreateFileW` takes UTF-16 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 core.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `LockedProgram` holds the open program handle and its path.
///     Its sibling is a plain path,
///     which another program could replace after checking.
/// Why:
///     Keeping the handle alive stops replacement while the raised part runs the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockedProgram = { path: string; fd: number };
/// ```
pub struct LockedProgram {
    /// The program path the raised part starts while this handle stays open.
    pub path: PathBuf,
    /// The open read-only handle that locks the file's bytes and name.
    _file: File,
}

/// What:
///     `LockOutcome` is whether the opened program matched,
///     changed or could not be opened.
///     Its sibling is `Result<LockedProgram, String>`,
///     which would not tell a swap from an I/O error.
/// Why:
///     A swapped program gets its refusal screen while an unreadable file is a plain failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockOutcome = { kind: 'locked'; program: LockedProgram } | { kind: 'changed' } | { kind: 'failed'; message: string };
/// ```
pub enum LockOutcome {
    /// The opened bytes match the expected fingerprint.
    Locked(
        /// The program whose handle stays open.
        LockedProgram,
    ),
    /// The opened bytes differ from the expected fingerprint.
    Changed,
    /// The program could not be opened or read.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `open_locked_program` opens one program with read sharing only,
///     optionally also allowing delete and rename for the resumable swap,
///     reads its bytes and compares them with the expected fingerprint.
/// Why:
///     The raised part starts only the exact wfwc-svc.exe the console checked,
///     and holds it so no other program can replace it meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openLockedProgram(path: string, expected: FileFingerprint, allowDelete: boolean): LockOutcome {
///   const fd = fs.openSync(path, fs.constants.O_RDONLY); // plus a lock against write/rename
///   const bytes = fs.readFileSync(fd);
///   if (!sameFingerprint(fingerprintBytes(bytes), expected)) return { kind: 'changed' };
///   return { kind: 'locked', program: { path, fd } };
/// }
/// ```
pub fn open_locked_program(
    path: &Path,
    expected: &FileFingerprint,
    allow_delete: bool,
) -> LockOutcome {
    // `share_mode` denies writes always and allows delete only when the service swaps its own copy.
    let share_mode: windows::Win32::Storage::FileSystem::FILE_SHARE_MODE = if allow_delete {
        FILE_SHARE_READ | FILE_SHARE_DELETE
    } else {
        FILE_SHARE_READ
    };
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    // SAFETY: the wide path outlives the call and the returned handle is owned below.
    let opened = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_READ.0,
            share_mode,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    let handle = match opened {
        Ok(value) => value,
        Err(error) => {
            return LockOutcome::Failed(format!(
                "cannot open the service program {}: {error}",
                path.display()
            ));
        }
    };
    // SAFETY: the handle came from CreateFileW and is owned by the File from here on.
    let mut file: File = unsafe { File::from_raw_handle(handle.0 as RawHandle) };
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = file.read_to_end(&mut bytes) {
        return LockOutcome::Failed(format!(
            "cannot read the service program {}: {error}",
            path.display()
        ));
    }
    // `fingerprint_bytes` computes the same hash the console sent.
    let actual: FileFingerprint = fingerprint_bytes(bytes.as_slice());
    if actual != *expected {
        // `LockOutcome::Changed` refuses a program that is not the one the console checked.
        return LockOutcome::Changed;
    }
    // `LockOutcome::Locked` keeps the open handle and its path for starting the program.
    return LockOutcome::Locked(LockedProgram {
        path: path.to_path_buf(),
        _file: file,
    });
}
