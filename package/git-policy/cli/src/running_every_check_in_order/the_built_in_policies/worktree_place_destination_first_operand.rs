//! What:
//!  The first plain token of a `git worktree add` region and its index in the whole argument list.
//! Why:
//!  A form this reading does not know still names its first plain token,
//!  so a refusal can quote a command as it would be accepted,
//!  while the destination itself stays unreadable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function firstPlainOperand(region: string[], offset: number): [number | undefined, string | undefined];
//! ```

use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;

/// What:
///  The first plain token of a `git worktree add` region and its index in the whole argument list.
/// Why:
///   A form this reading does not know still names its first plain token,
///  so a refusal can quote a command as it would be accepted,
///  while the destination itself stays unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstPlainOperand(region: string[], offset: number): [number | undefined, string | undefined];
/// ```
pub(super) fn first_plain_operand(
    region: &[OsString],
    offset: usize,
) -> (Option<usize>, Option<OsString>) {
    let mut options_ended: bool = false;
    for (found, token) in region.iter().enumerate() {
        let bytes: &[u8] = token.as_bytes();
        if !options_ended && bytes == b"--" {
            options_ended = true;
            continue;
        }
        if !options_ended && bytes.starts_with(b"-") && bytes != b"-" {
            continue;
        }
        return (Some(offset + found), Some(token.clone()));
    }
    return (None, None);
}
