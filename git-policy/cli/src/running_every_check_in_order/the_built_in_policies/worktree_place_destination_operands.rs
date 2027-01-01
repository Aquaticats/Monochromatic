//! What:
//!  The destination operand of a `git worktree move` region.
//! Why:
//!  A move takes two operands after its flags,
//!  and the second is the destination.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function moveDestinationOperand(region: string[], offset: number): [number, string];
//! ```

use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;

/// What:
///  The destination operand of a `git worktree move` region and its index in the whole argument list.
/// Why:
///   A move takes two operands after its flags,
///  and the second is the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveDestinationOperand(region: string[], offset: number): [number, string];
/// ```
pub(super) fn move_destination_operand(
    region: &[OsString],
    offset: usize,
) -> Option<(Option<usize>, Option<OsString>)> {
    let mut operands: Vec<(usize, &OsString)> = Vec::<(usize, &OsString)>::new();
    let mut options_ended: bool = false;
    for (position, token) in region.iter().enumerate() {
        let bytes: &[u8] = token.as_bytes();
        if !options_ended && bytes == b"--" {
            options_ended = true;
            continue;
        }
        if !options_ended && bytes.starts_with(b"-") && bytes != b"-" {
            if bytes == b"-h" || bytes == b"--help" || bytes == b"--help-all" {
                return None;
            }
            continue;
        }
        operands.push((offset + position, token));
    }
    if operands.len() != 2 {
        return None;
    }
    let (index, token): (usize, &OsString) = operands[1];
    return Some((Some(index), Some(token.clone())));
}
