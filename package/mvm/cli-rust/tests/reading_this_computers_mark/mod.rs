#![allow(dead_code)]
//! What:
//!     Reads this computer's machine id or host name as the program does.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use std::fs;

/// Read this computer's mark as today's `computerMark` reads it.
/// What:
///     `fn computer_mark_of_this_computer` reads `/etc/machine-id` trimmed when it holds text,
///     else `/proc/sys/kernel/hostname` trimmed.
///     Its sibling is today's `computerMark` in `package/mvm/cli/src/backend/computer-mark.ts:15`.
/// Why:
///     A note says it is ours only when its `computer` equals this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mark = (await readFile('/etc/machine-id', 'utf8')).trim() || hostname();
/// ```
pub(crate) fn computer_mark_of_this_computer() -> String {
    if let Ok(text) = fs::read_to_string("/etc/machine-id") {
        let trimmed: &str = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    let text: String =
        fs::read_to_string("/proc/sys/kernel/hostname").expect("the host name must be readable");
    return text.trim().to_owned();
}
