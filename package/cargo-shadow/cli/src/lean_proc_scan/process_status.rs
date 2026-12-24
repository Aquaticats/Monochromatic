//! What:
//! The readers of the text of `/proc/<pid>/status`.
//! Why:
//! The scan classifies a process whose entries it cannot read by what this file says,
//! and the status of another user's process is readable where its descriptors are not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function statusField(status: string, name: string): string | undefined
//! export function holdsNoFile(status: string): boolean
//! export function realUidOf(field: string): number | undefined
//! ```

/// What:
/// `fn status_field(status: &str, name: &str) -> Option<&str>` is one field of `/proc/<pid>/status`.
/// Why:
/// The status of another user's process is readable where its descriptors are not,
/// and it says as whom that process runs and whether it has any file at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusField = (status: string, name: string): string | undefined => status.split('\n').find((line) => line.startsWith(`${name}:`))?.slice(name.length + 1).trim();
/// ```
pub(crate) fn status_field<'a>(
    status: &'a str,
    name: &str,
) -> Option<&'a str> {
    for line in status.lines() {
        let Some(rest) = line.strip_prefix(name) else {
            continue;
        };
        let Some(value) = rest.strip_prefix(':') else {
            continue;
        };
        return Some(value.trim());
    }
    return None;
}

/// What:
/// `fn holds_no_file(status: &str) -> bool` says whether a process whose entries cannot be read still cannot hold any file:
/// it has ended,
/// or it is a kernel thread,
/// which has no descriptor table.
/// Why:
/// Neither can hold a record,
/// so neither is uncertainty a removal has to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsNoFile = (status: string): boolean => (statusField(status, 'State') ?? '').startsWith('Z') || statusField(status, 'Kthread') === '1';
/// ```
pub(crate) fn holds_no_file(status: &str) -> bool {
    let state: &str = status_field(status, "State").unwrap_or("");
    if state.starts_with('Z') {
        return true;
    }
    return status_field(status, "Kthread") == Some("1");
}

/// What:
/// `fn real_uid_of(field: &str) -> Option<u32>` is the real uid of a `/proc/<pid>/status` `Uid:` field,
/// which lists the real,
/// the effective,
/// the saved and the file-system uid in that order.
/// Why:
/// The real uid says as whom the process started,
/// which is the owner whose access decides whether it could reach a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realUidOf = (field: string): number | undefined => { const first = field.split(/\s+/u)[0]; return first === undefined ? undefined : Number(first); };
/// ```
pub(crate) fn real_uid_of(field: &str) -> Option<u32> {
    let first: &str = field.split_whitespace().next()?;
    return first.parse::<u32>().ok();
}
