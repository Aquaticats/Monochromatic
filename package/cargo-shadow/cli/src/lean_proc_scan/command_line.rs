//! What:
//! The command-line evidence of `/proc` scan:
//! a readable command line that names a path inside a folder keeps that folder.
//! Why:
//! The owner's rule of 2026-12-23 names a command line that names a path in the folder as evidence of use,
//! and an unreadable command line is evidence of nothing and keeps nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function argumentPathUnder(arg: Buffer, root: string): string | undefined
//! export function noteCommandLine(report: ScanReport, pid: number, entry: string, roots: string[]): void
//! ```
/// The file system read of the command line.
use std::fs;
/// The argument bytes and borrowed path.
use std::{
    ffi::OsStr,
    os::unix::ffi::OsStrExt,
    path::{
        Path,
        PathBuf,
    },
};
/// The use and scan report types.
use super::{
    ProcessUse,
    ScanReport,
};

/// What:
/// `pub(super) fn argument_path_under(argument: &[u8], root: &Path) -> Option<PathBuf>` is the path an argument names below
/// `root`,
/// when it names one.
/// Why:
/// Matching only at a path boundary avoids reading `/base/tree-other` as a path in `/base/tree`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argumentPathUnder = (arg: Buffer, root: string): string | undefined => { ... }
/// ```
pub(super) fn argument_path_under(
    argument: &[u8],
    root: &Path,
) -> Option<PathBuf> {
    let root_bytes: &[u8] = root.as_os_str().as_bytes();
    if root_bytes.is_empty() {
        return None;
    }
    let mut start: usize = 0;
    while start + root_bytes.len() <= argument.len() {
        if &argument[start..start + root_bytes.len()] != root_bytes {
            start += 1;
            continue;
        }
        let after: usize = start + root_bytes.len();
        let boundary_after: bool = after == argument.len() || argument[after] == b'/';
        let boundary_before: bool = start == 0
            || matches!(
                argument[start - 1],
                b' ' | b'\t' | b'=' | b':' | b'\'' | b'"' | b'(' | b','
            );
        if boundary_after && boundary_before {
            let mut end: usize = after;
            while end < argument.len()
                && !matches!(
                    argument[end],
                    b' ' | b'\t' | b'\'' | b'"' | b'(' | b')' | b','
                )
            {
                end += 1;
            }
            return Some(PathBuf::from(OsStr::from_bytes(&argument[start..end])));
        }
        start += 1;
    }
    return None;
}

/// What:
/// `pub(super) fn note_command_line(report, pid, entry, roots)` records one readable command line argument that names a path
/// under a root.
/// Why:
/// The owner's rule of 2026-12-23 names a command line that names a path in the folder as evidence that keeps it;
/// an unreadable command line is evidence of nothing and keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteCommandLine(report: ScanReport, pid: number, entry: string, roots: string[]): void { let bytes; try { bytes = readFileSync(join(entry, 'cmdline')); } catch { return; } for (const arg of bytes.toString().split('\0')) for (const root of roots) { const found = argumentPathUnder(Buffer.from(arg), root); if (found) { report.uses.push({ pid, how: 'cmdline', path: found }); return; } } }
/// ```
pub(super) fn note_command_line(
    report: &mut ScanReport,
    pid: i32,
    entry: &Path,
    roots: &[PathBuf],
) {
    let Ok(arguments) = fs::read(entry.join("cmdline")) else {
        return;
    };
    for argument in arguments.split(|byte| return *byte == 0) {
        if argument.is_empty() {
            continue;
        }
        for root in roots {
            if let Some(found) = argument_path_under(argument, root) {
                report.uses.push(ProcessUse {
                    pid,
                    how: "cmdline",
                    path: found,
                });
                return;
            }
        }
    }
}
